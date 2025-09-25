# {{project_name}}

A polyglot project for sharing **Rust** logic with **Kotlin/JVM** and **TypeScript** through native bindings and WASM.

Generated with: **{{kotlin_group}}**·**{{kotlin_package}}**·**{{npm_full_name}}**@**{{version}}** by **{{author}}**

## Features

- 🦀 **Rust core logic** - Write your business logic once in Rust
- ☕ **Kotlin/JVM bindings** - JNI-based native library with automatic loading
- 🌐 **TypeScript bindings** - WASM-based with full type definitions
- 🛠️ **Unified build system** - Single command builds all artifacts
- 📦 **Distribution ready** - Generates Maven JAR and NPM package
- 🎯 **Zero ceremony** - Consumers just add one dependency and it works

## Prerequisites

This project requires the following toolchains:

- **Rust** (1.70+) - [Install via rustup](https://rustup.rs/)
- **Node.js** (18+) & npm - [Download from nodejs.org](https://nodejs.org/)
- **Java** (11+) - Required for Gradle builds
- **wasm-pack** - Automatically installed by xtask if missing

**Platform-specific requirements:**

- **macOS**: Xcode command line tools (`xcode-select --install`)
- **Linux**: `build-essential` and `pkg-config`
- **Windows**: Visual Studio Build Tools or Visual Studio Community

The build system will automatically install missing Rust targets (`wasm32-unknown-unknown` and cross-compilation targets).

## Quick Start

### 1. Implement Your Logic

Add your Rust functions to `crates/core/src/lib.rs`:

```rust
pub fn calculate(input: f64) -> f64 {
    input * 2.0 + 1.0
}

pub fn process_text(text: &str) -> String {
    format!("Processed: {}", text.to_uppercase())
}
```

### 2. Build Everything

```bash
cargo run -p xtask -- build-all
```

Your artifacts will be in `artifacts/`:

- `artifacts/kotlin/{{project_name_kebab}}-{{version}}.jar` - Ready for Maven/Gradle
- `artifacts/typescript/[scoped-package-name]/` - Ready for NPM

## Build Commands

### All-in-One

```bash
cargo run -p xtask -- build-all    # Build everything
```

### Individual Components

```bash
cargo run -p xtask -- pack          # Build Rust natives + WASM
cargo run -p xtask -- build-kotlin  # Build Kotlin JAR only
cargo run -p xtask -- build-typescript  # Build TypeScript package only
```

## Adding New Functions

### 1. Add to Rust Core

Edit `crates/core/src/lib.rs`:

```rust
pub fn new_function(param: i32) -> String {
    format!("Result: {}", param)
}
```

### 2. Add JNI Binding

Edit `crates/jni/src/lib.rs`:

```rust
#[no_mangle]
pub extern "system" fn Java_{{kotlin_package_jni}}_CoreNative_new_1function(
    mut env: JNIEnv,
    _class: JClass,
    param: jint,
) -> jstring {
    let result = {{crate_core}}::new_function(param);
    env.new_string(result).expect("Failed to create string").into_raw()
}
```

### 3. Add WASM Binding

Edit `crates/wasm/src/lib.rs`:

```rust
#[wasm_bindgen]
pub fn new_function_wasm(param: i32) -> String {
    {{crate_core}}::new_function(param)
}
```

### 4. Update Wrappers

- **Kotlin**: Edit `bindings/kotlin-jni/src/main/kotlin/{{kotlin_package_path}}/Core.kt`
- **TypeScript**: Edit `bindings/typescript/src/index.ts`

## Project Structure

```
├── Cargo.toml                    # 🦀 Rust workspace
├── crates/
│   ├── core/                     # 🎯 Your Rust business logic
│   ├── jni/                      # ☕ JNI bindings for Kotlin
│   ├── wasm/                     # 🌐 WASM bindings for TypeScript
│   └── xtask/                    # 🛠️ Build automation
├── bindings/                     # 📄 Language-specific projects
│   ├── kotlin-jni/
│   │   ├── build.gradle.kts
│   │   └── src/main/kotlin/{{kotlin_package_path}}/Core.kt
│   └── typescript/
│       ├── package.json
│       └── src/index.ts
└── artifacts/                    # 📦 Generated build outputs
    ├── kotlin/{{project_name_kebab}}.jar
    └── typescript/[scoped-package-name]/
```

## Usage Examples

### Kotlin/JVM

```kotlin
repositories { mavenLocal() }
dependencies { implementation("{{kotlin_group}}:{{project_name_kebab}}:{{version}}") }
```

```kotlin
import {{kotlin_package}}.Core

fun main() {
    println(Core.add(5, 3))        // No setup needed!
    println(Core.greet("world"))
}
```

### TypeScript/Node.js

```bash
npm install {{npm_full_name}}
```

```typescript
import { initWasm, add, greet } from "{{npm_full_name}}";

await initWasm();
console.log(add(5, 3));
console.log(greet("world"));
```

## Cross-Platform Support

Builds for:

- macOS (ARM64 + x86_64)
- Linux (ARM64 + x86_64)
- Windows (x86_64)

To customize targets, edit the `TARGETS` constant in `crates/xtask/src/main.rs`.

## Publishing

### Maven Central

```bash
cd bindings/kotlin-jni
./gradlew publishToMavenLocal  # Test locally
./gradlew publish              # Publish to configured repository
```

### NPM Registry

```bash
cd artifacts/typescript/[scoped-package-name]/
npm publish --access public
```

## How It Works

1. **Rust Core**: Business logic in pure Rust
2. **JNI Layer**: Exposes Rust functions to JVM via `jni` crate
3. **WASM Layer**: Exposes Rust functions to JavaScript via `wasm-bindgen`
4. **Auto-loading**: Kotlin JAR embeds natives for all platforms and loads automatically
5. **Build Orchestration**: `xtask build-all` coordinates Rust → Gradle → npm builds
