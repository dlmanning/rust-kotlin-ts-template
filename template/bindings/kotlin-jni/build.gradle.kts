plugins {
    kotlin("jvm") version "1.9.25"
    `maven-publish`
    id("com.github.johnrengelman.shadow") version "8.1.1" apply false // optional fat jar
}

group = "{{kotlin_group}}"
version = "{{version}}"

repositories { mavenCentral() }
dependencies { implementation(kotlin("stdlib")) }
kotlin { jvmToolchain(17) }

// Run xtask to build/copy natives before packaging
val runXtaskPack by tasks.registering(Exec::class) {
    workingDir = project.projectDir.resolve("../../") // repo root
    commandLine("cargo", "run", "-p", "xtask", "--", "pack")
}
tasks.processResources { dependsOn(runXtaskPack) }

// (Optional) fat jar
// apply(plugin = "com.github.johnrengelman.shadow")
// tasks.named<com.github.jengelman.gradle.plugins.shadow.tasks.ShadowJar>("shadowJar") {
//     archiveClassifier.set("all")
//     minimize()
// }
// tasks.build { dependsOn("shadowJar") }

publishing {
    publications {
        create<MavenPublication>("mavenJava") {
            from(components["java"]) // or publish shadowJar instead
            pom {
                name.set("{{project_name}}")
                description.set("Kotlin wrapper around Rust via pure JNI")
            }
        }
    }
    repositories {
        mavenLocal()
        // maven { url = uri("https://your.repo") }
    }
}