use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use clap::Parser;
use handlebars::Handlebars;
use serde::{Deserialize, Serialize};

#[derive(Parser)]
#[command(name = "generate")]
#[command(about = "Generate a Rust-Kotlin-TypeScript project from template")]
struct Args {
    /// Project name (e.g., 'my-awesome-lib')
    #[arg(long)]
    name: Option<String>,

    /// Kotlin group ID (e.g., 'com.mycompany')
    #[arg(long)]
    kotlin_group: Option<String>,

    /// Kotlin package (e.g., 'com.mycompany.myproject')
    #[arg(long)]
    kotlin_package: Option<String>,

    /// NPM scope (e.g., '@mycompany' or empty for none)
    #[arg(long)]
    npm_scope: Option<String>,

    /// Initial version
    #[arg(long)]
    version: Option<String>,

    /// Author name
    #[arg(long)]
    author: Option<String>,

    /// Output directory (defaults to project name)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Skip interactive prompts, use defaults
    #[arg(long)]
    defaults: bool,
}

#[derive(Serialize, Deserialize)]
struct TemplateConfig {
    project_name: String,
    kotlin_group: String,
    kotlin_package: String,
    npm_scope: String,
    version: String,
    author: String,
    // Derived fields
    project_name_snake: String,
    project_name_kebab: String,
    kotlin_package_path: String,
    kotlin_package_jni: String,
    crate_core: String,
    crate_jni: String,
    crate_wasm: String,
    npm_full_name: String,
}

impl TemplateConfig {
    fn new(
        project_name: String,
        kotlin_group: String,
        kotlin_package: String,
        npm_scope: String,
        version: String,
        author: String,
    ) -> Self {
        let project_name_snake = to_snake_case(&project_name);
        let project_name_kebab = to_kebab_case(&project_name);
        let kotlin_package_path = kotlin_package.replace('.', "/");
        let kotlin_package_jni = kotlin_package.replace('.', "_");
        let crate_core = format!("{}_core", project_name_snake);
        let crate_jni = format!("{}_jni", project_name_snake);
        let crate_wasm = format!("{}_wasm", project_name_snake);
        let npm_full_name = if npm_scope.is_empty() {
            project_name_kebab.clone()
        } else {
            format!("{}/{}", npm_scope, project_name_kebab)
        };

        Self {
            project_name,
            kotlin_group,
            kotlin_package,
            npm_scope,
            version,
            author,
            project_name_snake,
            project_name_kebab,
            kotlin_package_path,
            kotlin_package_jni,
            crate_core,
            crate_jni,
            crate_wasm,
            npm_full_name,
        }
    }
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    let chars = s.chars().peekable();

    for ch in chars {
        if ch.is_ascii_uppercase() {
            if !result.is_empty() && !result.ends_with('_') {
                result.push('_');
            }
            result.push(ch.to_ascii_lowercase());
        } else if ch == '-' || ch == ' ' {
            if !result.is_empty() && !result.ends_with('_') {
                result.push('_');
            }
        } else {
            result.push(ch);
        }
    }

    result
}

fn to_kebab_case(s: &str) -> String {
    let mut result = String::new();
    let chars = s.chars().peekable();

    for ch in chars {
        if ch.is_ascii_uppercase() {
            if !result.is_empty() && !result.ends_with('-') {
                result.push('-');
            }
            result.push(ch.to_ascii_lowercase());
        } else if ch == '_' || ch == ' ' {
            if !result.is_empty() && !result.ends_with('-') {
                result.push('-');
            }
        } else {
            result.push(ch);
        }
    }

    result
}

fn prompt(question: &str, default: &str, skip_interactive: bool) -> String {
    if skip_interactive {
        return default.to_string();
    }

    print!("{} [{}]: ", question, default);
    use std::io::{self, Write};
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();

    if input.is_empty() {
        default.to_string()
    } else {
        input.to_string()
    }
}

fn collect_config(args: &Args) -> TemplateConfig {
    let project_name = args.name.clone().unwrap_or_else(|| {
        prompt(
            "Project name (e.g., 'my-awesome-lib')",
            "my-project",
            args.defaults,
        )
    });

    let kotlin_group = args.kotlin_group.clone().unwrap_or_else(|| {
        prompt(
            "Kotlin group ID (e.g., 'com.mycompany')",
            "com.example",
            args.defaults,
        )
    });

    let default_kotlin_package = format!("{}.{}", kotlin_group, to_snake_case(&project_name));
    let kotlin_package = args
        .kotlin_package
        .clone()
        .unwrap_or_else(|| prompt("Kotlin package", &default_kotlin_package, args.defaults));

    let npm_scope = args.npm_scope.clone().unwrap_or_else(|| {
        prompt(
            "NPM scope (e.g., '@mycompany' or empty for none)",
            "",
            args.defaults,
        )
    });

    let version = args
        .version
        .clone()
        .unwrap_or_else(|| prompt("Initial version", "0.1.0", args.defaults));

    let author = args
        .author
        .clone()
        .unwrap_or_else(|| prompt("Author name", "Your Name", args.defaults));

    TemplateConfig::new(
        project_name,
        kotlin_group,
        kotlin_package,
        npm_scope,
        version,
        author,
    )
}

fn copy_and_process_template(
    src_dir: &Path,
    dest_dir: &Path,
    config: &TemplateConfig,
    handlebars: &Handlebars,
) -> Result<()> {
    if !src_dir.exists() {
        return Err(anyhow::anyhow!(
            "Template directory not found: {}",
            src_dir.display()
        ));
    }

    fs::create_dir_all(dest_dir).context("Failed to create output directory")?;

    for entry in fs::read_dir(src_dir).context("Failed to read template directory")? {
        let entry = entry?;
        let src_path = entry.path();
        let file_name = entry.file_name();
        let file_name_str = file_name.to_string_lossy();

        // Process filename with legacy placeholders first
        let legacy_processed = file_name_str.replace("__PKG__", &config.kotlin_package_path);

        // Process filename through handlebars
        let processed_name = handlebars
            .render_template(&legacy_processed, config)
            .context("Failed to process filename")?;

        // Remove .tmpl extension if present
        let final_name = if processed_name.ends_with(".tmpl") {
            &processed_name[..processed_name.len() - 5]
        } else {
            &processed_name
        };

        let dest_path = dest_dir.join(final_name);

        if src_path.is_dir() {
            copy_and_process_template(&src_path, &dest_path, config, handlebars)?;
        } else {
            // Process file content through handlebars
            match fs::read_to_string(&src_path) {
                Ok(content) => {
                    // Process legacy placeholders first
                    let legacy_processed = content
                        .replace("__PKG__", &config.kotlin_package)
                        .replace("__PKG_PATH__", &config.kotlin_package_path)
                        .replace("__JNI_BASENAME__", &config.crate_jni);

                    let processed_content = handlebars
                        .render_template(&legacy_processed, config)
                        .with_context(|| {
                        format!("Failed to process template file: {}", src_path.display())
                    })?;
                    fs::write(&dest_path, processed_content).with_context(|| {
                        format!("Failed to write file: {}", dest_path.display())
                    })?;
                }
                Err(_) => {
                    // Binary file, just copy
                    fs::copy(&src_path, &dest_path)
                        .with_context(|| format!("Failed to copy file: {}", src_path.display()))?;
                }
            }

            // Preserve executable permissions
            if src_path.extension().and_then(|ext| ext.to_str()) == Some("sh")
                || file_name_str.contains("gradlew")
            {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mut perms = fs::metadata(&dest_path)?.permissions();
                    perms.set_mode(0o755);
                    fs::set_permissions(&dest_path, perms)?;
                }
            }
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("🦀 Rust-Kotlin-TypeScript Template Generator\n");

    let config = collect_config(&args);

    let output_dir = args
        .output
        .unwrap_or_else(|| PathBuf::from(&config.project_name_kebab));

    println!("\n📋 Configuration:");
    println!("   Project name: {}", config.project_name);
    println!("   Kotlin group: {}", config.kotlin_group);
    println!("   Kotlin package: {}", config.kotlin_package);
    println!(
        "   NPM scope: {}",
        if config.npm_scope.is_empty() {
            "(none)"
        } else {
            &config.npm_scope
        }
    );
    println!("   Version: {}", config.version);
    println!("   Author: {}", config.author);
    println!("   Output directory: {}\n", output_dir.display());

    if output_dir.exists() {
        if !args.defaults {
            print!(
                "Directory {} exists. Overwrite? [y/N]: ",
                output_dir.display()
            );
            use std::io::{self, Write};
            io::stdout().flush().unwrap();

            let mut response = String::new();
            io::stdin().read_line(&mut response).unwrap();
            if response.trim().to_lowercase() != "y" {
                println!("Aborted.");
                return Ok(());
            }
        }
        fs::remove_dir_all(&output_dir)?;
    }

    // Set up handlebars
    let mut handlebars = Handlebars::new();
    handlebars.set_strict_mode(true);

    // Register snake_case helper
    handlebars.register_helper(
        "snake_case",
        Box::new(
            |h: &handlebars::Helper,
             _: &Handlebars,
             _: &handlebars::Context,
             _: &mut handlebars::RenderContext,
             out: &mut dyn handlebars::Output|
             -> handlebars::HelperResult {
                let value = h.param(0).unwrap().render();
                out.write(&to_snake_case(&value))?;
                Ok(())
            },
        ),
    );

    // Register kebab_case helper
    handlebars.register_helper(
        "kebab_case",
        Box::new(
            |h: &handlebars::Helper,
             _: &Handlebars,
             _: &handlebars::Context,
             _: &mut handlebars::RenderContext,
             out: &mut dyn handlebars::Output|
             -> handlebars::HelperResult {
                let value = h.param(0).unwrap().render();
                out.write(&to_kebab_case(&value))?;
                Ok(())
            },
        ),
    );

    // Register replace helper
    handlebars.register_helper(
        "replace",
        Box::new(
            |h: &handlebars::Helper,
             _: &Handlebars,
             _: &handlebars::Context,
             _: &mut handlebars::RenderContext,
             out: &mut dyn handlebars::Output|
             -> handlebars::HelperResult {
                let value = h.param(0).unwrap().render();
                let from = h.param(1).unwrap().render();
                let to = h.param(2).unwrap().render();
                out.write(&value.replace(&from, &to))?;
                Ok(())
            },
        ),
    );

    // Copy and process template
    let template_dir = Path::new("template");
    copy_and_process_template(template_dir, &output_dir, &config, &handlebars)?;

    println!("✅ Project generated successfully!");
    println!("📝 Next steps:");
    println!("   cd {}", output_dir.display());
    println!("   cargo run -p xtask -- build-all");

    Ok(())
}
