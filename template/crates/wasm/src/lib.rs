use wasm_bindgen::prelude::*;
use {{crate_core}}::{add, greet};

#[wasm_bindgen] pub fn add_wasm(a: i32, b: i32) -> i32 { add(a, b) }
#[wasm_bindgen] pub fn greet_wasm(name: &str) -> String { greet(name) }