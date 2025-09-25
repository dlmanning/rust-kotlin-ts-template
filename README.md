# Rust-Kotlin-TypeScript Template Generator

A **meta-template generator** that creates customized polyglot projects for sharing **Rust** logic with **Kotlin/JVM** and **TypeScript** through native bindings and WASM.

## Features

- 🦀 **Rust-based generator** - Pure Rust CLI tool using `handlebars` templating
- 🎯 **Zero configuration** - Generated projects have all names pre-configured
- ☕ **Kotlin/JVM bindings** - JNI-based native library with automatic loading
- 🌐 **TypeScript bindings** - WASM-based with full type definitions
- 🛠️ **Unified build system** - Single command builds all artifacts
- 📦 **Distribution ready** - Generates Maven JAR and NPM packages
- 🚀 **Interactive & scriptable** - CLI with prompts or `--defaults` mode

## Prerequisites

Ensure you have the following toolchains installed:

- **Rust** (1.70+) - [Install via rustup](https://rustup.rs/)
- **Node.js** (18+) & npm - [Download from nodejs.org](https://nodejs.org/)
- **Java** (11+) - Required for Gradle builds

**Platform-specific requirements:**
- **macOS**: Xcode command line tools (`xcode-select --install`)
- **Linux**: `build-essential` and `pkg-config`
- **Windows**: Visual Studio Build Tools or Visual Studio Community

The build system will automatically install `wasm-pack` and required Rust targets as needed.

## Quick Start

### 1. Generate Your Project

```bash
cargo run -p template-gen -- \
  --name "awesome-calculator" \
  --kotlin-group "com.example" \
  --kotlin-package "com.example.calculator" \
  --npm-scope "@example" \
  --version "1.0.0" \
  --author "Your Name" \
  --output my-project
```

Or use interactive mode:
```bash
cargo run -p template-gen
```

### 2. Implement Your Logic

Navigate to your generated project and add Rust functions to `crates/core/src/lib.rs`:

```rust
pub fn calculate(input: f64) -> f64 {
    input * 2.0 + 1.0
}

pub fn process_text(text: &str) -> String {
    format!("Processed: {}", text.to_uppercase())
}
```

### 3. Build Everything

```bash
cd my-project
cargo run -p xtask -- build-all
```

Your artifacts will be in `artifacts/`:
- `artifacts/kotlin/awesome-calculator-1.0.0.jar` - Ready for Maven/Gradle
- `artifacts/typescript/example-awesome-calculator/` - Ready for NPM

## Generator Options

```
USAGE:
    generate [OPTIONS]

OPTIONS:
        --name <NAME>                Project name (e.g., 'my-awesome-lib')
        --kotlin-group <GROUP>       Kotlin group ID (e.g., 'com.mycompany')
        --kotlin-package <PACKAGE>   Kotlin package (e.g., 'com.mycompany.myproject')
        --npm-scope <SCOPE>          NPM scope (e.g., '@mycompany' or '' for none)
        --version <VERSION>          Initial version [default: 0.1.0]
        --author <AUTHOR>            Author name
    -o, --output <OUTPUT>            Output directory [default: project name]
        --defaults                   Skip interactive prompts, use defaults
    -h, --help                       Print help information
```

## Generated Project Structure

```
my-project/
├── Cargo.toml                      # 🦀 Rust workspace
├── crates/
│   ├── core/                       # 🎯 Your Rust business logic
│   ├── jni/                        # ☕ JNI bindings for Kotlin
│   ├── wasm/                       # 🌐 WASM bindings for TypeScript
│   └── xtask/                      # 🛠️ Build automation (no config files!)
├── bindings/
│   ├── kotlin-jni/                 # 📄 Gradle project
│   │   ├── build.gradle.kts
│   │   └── src/main/kotlin/.../Core.kt
│   └── typescript/                 # 📄 NPM package
│       ├── package.json
│       └── src/index.ts
└── artifacts/                      # 📦 Generated build outputs
    ├── kotlin/my-project.jar
    └── typescript/my-project/
```

## Generated Project Commands

Each generated project includes these build commands:

```bash
cargo run -p xtask -- build-all         # Build everything
cargo run -p xtask -- build-kotlin      # Build Kotlin JAR only
cargo run -p xtask -- build-typescript  # Build TypeScript package only
```

## Usage Examples

### Kotlin/JVM
```kotlin
repositories { mavenLocal() }
dependencies { implementation("com.example:awesome-calculator:1.0.0") }
```

```kotlin
import com.example.calculator.Core

fun main() {
    println(Core.add(5, 3))        // No setup needed!
    println(Core.greet("world"))
}
```

### TypeScript/Node.js
```bash
npm install @example/awesome-calculator
```

```typescript
import { initWasm, add, greet } from '@example/awesome-calculator';

await initWasm();
console.log(add(5, 3));
console.log(greet("world"));
```

## How It Works

1. **Meta-Template**: `template/` directory contains full project structure with `{{placeholders}}`
2. **Handlebars Processing**: Rust generator processes all files and directories with user's values
3. **Name Derivation**: Automatically converts names (snake_case, kebab-case, directory paths)
4. **Zero Config**: Generated projects have all values baked in - no config files needed
5. **Build System**: Each project includes custom xtask for building all artifacts

## Customizing Generated Projects

### Adding Rust Functions

1. **Add to core**: Edit `crates/core/src/lib.rs` in your generated project
2. **Add JNI binding**: Edit `crates/jni/src/lib.rs`
3. **Add WASM binding**: Edit `crates/wasm/src/lib.rs`
4. **Update wrappers**: Edit Kotlin and TypeScript wrapper files

### Cross-Platform Support

Generated projects support:
- macOS (ARM64 + x86_64)
- Linux (ARM64 + x86_64)
- Windows (x86_64)

Edit the `TARGETS` constant in `crates/xtask/src/main.rs` to customize.

## Publishing Generated Artifacts

### Maven Central
```bash
cd bindings/kotlin-jni
./gradlew publishToMavenLocal  # Test locally
./gradlew publish              # Publish to configured repository
```

### NPM Registry
```bash
cd artifacts/typescript/example-awesome-calculator/
npm publish --access public
```

## Contributing

1. Fork this generator repository
2. Make your changes to the generator or template
3. Test with `cargo run -p template-gen -- --name test --defaults --output test-proj`
4. Submit a pull request

## License

This template generator is provided under [MIT License](LICENSE). Projects created from this template can use any license.