use anyhow::{Context, Result, bail};
use camino::Utf8PathBuf as P;
use std::{env, process::Command};

// Configuration baked in during template generation
const RUST_JNI_NAME: &str = "{{crate_jni}}";
const KOTLIN_ARTIFACT: &str = "{{project_name_kebab}}";
const KOTLIN_VERSION: &str = "{{version}}";
const KOTLIN_PACKAGE: &str = "{{kotlin_package}}";
const NPM_SCOPE: &str = "{{npm_scope}}";
const NPM_NAME: &str = "{{project_name_kebab}}";
const TARGETS: &[&str] = &["aarch64-apple-darwin", "x86_64-apple-darwin"];

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("prepare") => prepare(),
        Some("pack")    => pack_all(),
        Some("build-all") => build_all_artifacts(),
        Some("build-kotlin") => build_kotlin(),
        Some("build-typescript") => build_typescript(),
        _ => {
            eprintln!("usage: cargo run -p xtask -- [prepare|pack|build-all|build-kotlin|build-typescript]");
            Ok(())
        }
    }
}

fn root() -> Result<P> {
    // compile-time dir = crates/xtask; go up two levels
    let here = P::from_path_buf(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))).unwrap();
    Ok(here.parent().unwrap().parent().unwrap().to_path_buf())
}

fn get_root() -> Result<P> {
    root()
}

fn prepare() -> Result<()> {
    println!("✓ Templates are already processed by the generator - no preparation needed");
    Ok(())
}

fn pack_all() -> Result<()> {
    let r = get_root()?;

    // Build WASM for both JNI use and TypeScript use
    run("rustup", &["target", "add", "wasm32-unknown-unknown"]).ok();
    if run("wasm-pack", &["--version"]).is_err() {
        run("cargo", &["install", "wasm-pack"])?;
    }
    let wasm_crate = r.join("crates/wasm");

    // Build WASM with nodejs target for better TypeScript compatibility
    let pkg_dir = r.join("crates/wasm/pkg");
    run("wasm-pack", &["build", wasm_crate.as_str(), "--target", "nodejs", "--release", "--out-dir", pkg_dir.as_str()])?;

    // Copy WASM files to TypeScript directory for building
    copy_wasm_for_typescript(&r)?;

    // Build JNI natives for each target
    for t in TARGETS {
        run("rustup", &["target", "add", t]).ok();
        run("cargo", &["build","-p",RUST_JNI_NAME,"--release","--target",t])?;
        copy_native(&r, t)?;
    }
    println!("✓ packed JNI resources");
    Ok(())
}

fn copy_native(r: &P, triple: &str) -> Result<()> {
    let (folder, fname) = match triple {
        t if t.starts_with("x86_64-unknown-linux") => ("linux-x86_64",  format!("lib{}.so", RUST_JNI_NAME)),
        t if t.starts_with("aarch64-unknown-linux")=> ("linux-aarch64", format!("lib{}.so", RUST_JNI_NAME)),
        "x86_64-apple-darwin" => ("macos-x86_64",  format!("lib{}.dylib", RUST_JNI_NAME)),
        "aarch64-apple-darwin"=> ("macos-aarch64",  format!("lib{}.dylib", RUST_JNI_NAME)),
        "x86_64-pc-windows-msvc"=>("windows-x86_64", format!("{}.dll", RUST_JNI_NAME)),
        _ => bail!("unmapped target: {triple}")
    };
    let src = r.join(format!("target/{triple}/release/{fname}"));
    let pkg_path = KOTLIN_PACKAGE.replace('.', "/");
    let dst_dir = r.join(format!("bindings/kotlin-jni/src/main/resources/{}/natives/{}", pkg_path, folder));
    std::fs::create_dir_all(&dst_dir)?;
    std::fs::copy(&src, dst_dir.join(&fname))
        .with_context(|| format!("copy {} -> {}", src, dst_dir.join(&fname)))?;
    println!("  {} -> {}/{}", src, folder, fname);
    Ok(())
}

fn copy_wasm_for_typescript(r: &P) -> Result<()> {
    let wasm_pkg_dir = r.join("crates/wasm/pkg");
    let ts_wasm_dir = r.join("bindings/typescript/wasm");

    // Remove existing wasm directory to ensure clean copy
    if ts_wasm_dir.exists() {
        std::fs::remove_dir_all(&ts_wasm_dir)?;
    }

    // Copy all WASM artifacts to TypeScript wasm directory
    copy_dir_recursive(&wasm_pkg_dir, &ts_wasm_dir)
        .with_context(|| format!("copy WASM from {} to {}", wasm_pkg_dir, ts_wasm_dir))?;

    println!("✓ copied WASM to TypeScript directory");
    Ok(())
}

fn run(cmd: &str, args: &[&str]) -> Result<()> {
    let st = Command::new(cmd).args(args).status()
        .with_context(|| format!("spawn {} {:?}", cmd, args))?;
    if !st.success() { bail!("{cmd} {:?} failed", args); }
    Ok(())
}

fn host_triple() -> Result<String> {
    let out = Command::new("rustc").arg("-vV").output()?;
    let s = String::from_utf8(out.stdout)?;
    Ok(s.lines().find(|l| l.starts_with("host:"))
      .and_then(|l| l.split_once(':')).map(|(_,v)| v.trim().to_string())
      .unwrap())
}

fn build_all_artifacts() -> Result<()> {

    println!("🏗️  Building all artifacts...");

    // 1. Prepare templates
    println!("1️⃣  Preparing templates...");
    prepare()?;

    // 2. Build Rust natives and WASM
    println!("2️⃣  Building Rust components...");
    pack_all()?;

    // 3. Build Kotlin JAR
    println!("3️⃣  Building Kotlin JAR...");
    build_kotlin()?;

    // 4. Build TypeScript package
    println!("4️⃣  Building TypeScript package...");
    build_typescript()?;

    println!("✅ All artifacts built successfully!");
    println!("📦 Artifacts available in: ./artifacts/");

    Ok(())
}

fn build_kotlin() -> Result<()> {
    let r = get_root()?;

    // Build the JAR
    let kotlin_dir = r.join("bindings/kotlin-jni");
    run_in_dir(&kotlin_dir, "./gradlew", &["build", "--quiet"])?;

    // Copy JAR to artifacts directory
    let jar_name = format!("{}-{}.jar", KOTLIN_ARTIFACT, KOTLIN_VERSION);
    let src_jar = kotlin_dir.join("build/libs").join(&jar_name);
    let dst_jar = r.join("artifacts/kotlin").join(&jar_name);

    std::fs::create_dir_all(r.join("artifacts/kotlin"))?;
    std::fs::copy(&src_jar, &dst_jar)
        .with_context(|| format!("copy {} -> {}", src_jar, dst_jar))?;

    println!("✓ Kotlin JAR: artifacts/kotlin/{}", jar_name);
    Ok(())
}

fn build_typescript() -> Result<()> {
    let r = get_root()?;

    // Build the TypeScript package
    let ts_dir = r.join("bindings/typescript");
    // Install dependencies if needed
    if !ts_dir.join("node_modules").exists() {
        run_in_dir(&ts_dir, "npm", &["install"])?;
    }
    // Skip prebuild since xtask already prepared WASM files
    run_in_dir(&ts_dir, "npm", &["run", "build"])?;

    // Copy built package to artifacts directory
    let pkg_name = if NPM_SCOPE.is_empty() {
        NPM_NAME.to_string()
    } else {
        format!("{}-{}", &NPM_SCOPE[1..], NPM_NAME) // remove @ from scope
    };

    let src_dist = ts_dir.join("dist");
    let src_wasm = ts_dir.join("wasm");
    let src_pkg = ts_dir.join("package.json");

    let dst_dir = r.join("artifacts/typescript").join(&pkg_name);
    std::fs::create_dir_all(&dst_dir)?;

    // Copy dist, wasm, and package.json
    copy_dir_recursive(&src_dist, &dst_dir.join("dist"))?;
    copy_dir_recursive(&src_wasm, &dst_dir.join("wasm"))?;
    std::fs::copy(&src_pkg, &dst_dir.join("package.json"))?;

    println!("✓ TypeScript package: artifacts/typescript/{}/", pkg_name);
    Ok(())
}

fn run_in_dir(dir: &P, cmd: &str, args: &[&str]) -> Result<()> {
    let st = Command::new(cmd).args(args).current_dir(dir).status()
        .with_context(|| format!("spawn {} {:?} in {}", cmd, args, dir))?;
    if !st.success() { bail!("{cmd} {:?} failed in {}", args, dir); }
    Ok(())
}

fn copy_dir_recursive(src: &P, dst: &P) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let src_path = P::from_path_buf(entry.path()).unwrap();
        let file_name = entry.file_name();
        let dst_path = dst.join(file_name.to_string_lossy().as_ref());

        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            std::fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}