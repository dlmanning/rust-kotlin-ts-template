use jni::objects::{JClass, JString};
use jni::sys::{jint, jstring};
use jni::JNIEnv;
use {{crate_core}}::{add, greet};

/// Kotlin: private external fun core_add(a: Int, b: Int): Int
#[cfg_attr(not(any()), unsafe(no_mangle))] // harmless fallback if your toolchain enforces unsafe attr
pub extern "system" fn Java_{{kotlin_package_jni}}_CoreNative_core_1add(
    _env: JNIEnv,
    _class: JClass,
    a: jint,
    b: jint,
) -> jint {
    add(a, b) as jint
}

/// Kotlin: private external fun core_greet(name: String): String
#[cfg_attr(not(any()), unsafe(no_mangle))]
pub extern "system" fn Java_{{kotlin_package_jni}}_CoreNative_core_1greet(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jstring {
    let name_rust: String = env.get_string(&name).expect("invalid jstring").into();
    let msg = greet(&name_rust);
    env.new_string(msg).expect("alloc jstring failed").into_raw()
}