//! Генератор WIT из JSON ABI: `cargo run -p ufc-vm-wasm --example gen_wit -- <abi.json> <out.wit>`.
//!
//! serde_json используется только здесь (инструментарий, dev-зависимость) и в
//! тестах; consensus-путь остаётся бинарным (`ufc_core::abi_codec`).

use std::{env, error::Error, fs, path::PathBuf};
use ufc_vm_wasm::{json_abi::AbiDocument, wit::generate_wit};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let input = PathBuf::from(args.next().ok_or("usage: gen_wit <abi.json> <out.wit>")?);
    let output = PathBuf::from(args.next().ok_or("usage: gen_wit <abi.json> <out.wit>")?);
    let raw = fs::read_to_string(&input)?;
    let value: serde_json::Value = serde_json::from_str(&raw)?;
    let abi = value.get("abi").unwrap_or(&value);
    let document: AbiDocument = serde_json::from_value(abi.clone())?;
    fs::write(output, generate_wit(&document)?)?;
    Ok(())
}
