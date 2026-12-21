//! Частичная генерация WIT из JSON ABI (UFC-032, P1-07).
//!
//! Component model не имеет нативных `u256`/`i256`/адресов и map фиксированной
//! длины, поэтому lowering описано явно: big ints и адреса становятся
//! `list<u8>` (32 байта LE, дополнительный код для `i256`), `fixed_map` —
//! `list<tuple<K,V>>`, объявленная длина проверяется каноническим декодером.
//! Сгенерированный текст не валидируется WIT-парсером (задел, не контракт).
//!
//! TODO(ADR-0007 amendment): схема lowering и имя пакета не зафиксированы ADR.

use crate::json_abi::{validate_document, AbiDocument, AbiError, AbiTypeSpec};

/// Имя WIT-пакета (provisional, требует ревью ADR-0007).
const WIT_PACKAGE: &str = "ufc:contract@0.1.0";

const RESERVED: &[&str] = &[
    "as",
    "borrow",
    "char",
    "constructor",
    "enum",
    "export",
    "f32",
    "f64",
    "flags",
    "from",
    "func",
    "import",
    "include",
    "interface",
    "list",
    "option",
    "own",
    "package",
    "record",
    "resource",
    "result",
    "s16",
    "s32",
    "s64",
    "s8",
    "static",
    "string",
    "tuple",
    "type",
    "u16",
    "u32",
    "u64",
    "u8",
    "use",
    "variant",
    "with",
    "world",
    "bool",
];

/// Преобразует имя ABI в корректный идентификатор WIT или даёт типизированную ошибку.
fn wit_name(name: &str) -> Result<String, AbiError> {
    let mut converted = String::with_capacity(name.len());
    for (index, ch) in name.chars().enumerate() {
        match ch {
            '_' | '-' => {
                if !converted.is_empty() && !converted.ends_with('-') {
                    converted.push('-');
                }
            }
            ch if ch.is_ascii_uppercase() => {
                if index > 0 && !converted.ends_with('-') {
                    converted.push('-');
                }
                converted.push(ch.to_ascii_lowercase());
            }
            ch if ch.is_ascii_lowercase() || ch.is_ascii_digit() => converted.push(ch),
            _ => {
                return Err(AbiError::InvalidName {
                    name: name.to_owned(),
                })
            }
        }
    }
    let valid = !converted.is_empty()
        && !converted.ends_with('-')
        && converted.as_bytes()[0].is_ascii_alphabetic()
        && !RESERVED.contains(&converted.as_str());
    if valid {
        Ok(converted)
    } else {
        Err(AbiError::InvalidName {
            name: name.to_owned(),
        })
    }
}

/// Lowering типа ABI в тип WIT (полная поддержка всех типов P1-07).
fn wit_type(ty: &AbiTypeSpec) -> String {
    match ty {
        AbiTypeSpec::U256 | AbiTypeSpec::I256 | AbiTypeSpec::Address | AbiTypeSpec::Bytes => {
            "list<u8>".to_owned()
        }
        AbiTypeSpec::Bool => "bool".to_owned(),
        AbiTypeSpec::String => "string".to_owned(),
        AbiTypeSpec::Array { element } => format!("list<{}>", wit_type(element)),
        AbiTypeSpec::FixedMap { key, value, .. } => {
            format!("list<tuple<{}, {}>>", wit_type(key), wit_type(value))
        }
    }
}

fn doc_line(out: &mut String, text: &str) {
    out.push_str("  /// ");
    out.push_str(text);
    out.push('\n');
}

/// Генерирует WIT-описание интерфейса по ABI. Частичная генерация честно
/// документирована в комментариях: lossy-lowering для 256-битных чисел и map.
pub fn generate_wit(doc: &AbiDocument) -> Result<String, AbiError> {
    validate_document(doc)?;

    let mut out = String::new();
    out.push_str(&format!("package {WIT_PACKAGE};\n\n"));
    out.push_str("/// Сгенерировано из JSON ABI (UFC-032). Частичная генерация:\n");
    out.push_str("/// u256/i256/address → list<u8> (32 байта LE, i256 — дополнительный код);\n");
    out.push_str("/// fixed_map → list<tuple<K,V>>, длина проверяется каноническим декодером.\n");
    out.push_str("interface api {\n");

    for function in &doc.functions {
        let name = wit_name(&function.name)?;
        let mut params = Vec::with_capacity(function.inputs.len());
        for param in &function.inputs {
            let param_name = wit_name(&param.name)?;
            params.push(format!("{}: {}", param_name, wit_type(&param.ty)));
        }
        doc_line(&mut out, &signature_preview(function));

        let result = match function.outputs.len() {
            0 => String::new(),
            1 => format!(" -> {}", wit_type(&function.outputs[0].ty)),
            _ => {
                let outputs: Vec<String> = function
                    .outputs
                    .iter()
                    .map(|param| wit_type(&param.ty))
                    .collect();
                format!(" -> ({})", outputs.join(", "))
            }
        };
        out.push_str(&format!(
            "  {}: func({}){};\n\n",
            name,
            params.join(", "),
            result
        ));
    }

    if !doc.events.is_empty() {
        for event in &doc.events {
            let record = format!("{}-event", wit_name(&event.name)?);
            doc_line(&mut out, &format!("event {}", event.name));
            out.push_str(&format!("  record {} {{\n", record));
            for field in &event.fields {
                out.push_str(&format!(
                    "    {}: {},\n",
                    wit_name(&field.name)?,
                    wit_type(&field.ty)
                ));
            }
            out.push_str("  }\n\n");
        }

        let cases: Vec<String> = doc
            .events
            .iter()
            .map(|event| {
                let record = format!("{}-event", wit_name(&event.name)?);
                Ok(format!("{}({})", wit_name(&event.name)?, record))
            })
            .collect::<Result<_, AbiError>>()?;
        out.push_str(&format!(
            "  variant events {{\n    {},\n  }}\n\n",
            cases.join(",\n    ")
        ));
    }

    out.push_str("}\n\nworld contract {\n  export api;\n}\n");
    Ok(out)
}

fn signature_preview(function: &crate::json_abi::FunctionAbi) -> String {
    let types: Vec<String> = function
        .inputs
        .iter()
        .map(|param| param.ty.canonical_name())
        .collect();
    format!("{}({})", function.name, types.join(","))
}
