// @ts-ignore
import { add_wasm, greet_wasm } from "../wasm/{{crate_wasm}}.js";

export async function initWasm(): Promise<void> {
  // For nodejs target, no explicit initialization needed
}
export const add = (a: number, b: number) => add_wasm(a, b);
export const greet = (name: string) => greet_wasm(name);