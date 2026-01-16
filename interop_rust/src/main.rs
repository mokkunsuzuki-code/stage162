// MIT License © 2025 Motohiro Suzuki

mod cli;
mod out;
mod vectors;

use std::fs;
use std::io::{self, Read};

use clap::Parser;
use serde_json::Value;

use cli::Cli;
use out::{Check, Out, Source};

fn main() {
    let args = Cli::parse();

    let (root, source) = match load_root(&args) {
        Ok(x) => x,
        Err(e) => {
            let out = Out::fail(
                Source {
                    kind: "error".to_string(),
                    path: None,
                    case_index: None,
                },
                vec![e],
                vec![],
            );
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
            std::process::exit(1);
        }
    };

    let case = match vectors::pick_case(root, args.case_index) {
        Ok(c) => c,
        Err(e) => {
            let out = Out::fail(source, vec![e], vec![]);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
            std::process::exit(1);
        }
    };

    // Stage163-1: “箱”の固定（I/O と JSON 形だけ安定させる）
    // 次の Stage163-2 で TLV/verify/derive を実装して ok=true にする。
    let mut checks: Vec<Check> = vec![];

    // ここで case が dictっぽいかだけ確認（最低限）
    match case {
        Value::Object(_) => checks.push(Check {
            name: "load_vectors_and_pick_case".to_string(),
            ok: true,
            detail: "ok".to_string(),
        }),
        _ => {
            let out = Out::fail(
                source,
                vec!["picked case is not an object".to_string()],
                vec![Check {
                    name: "load_vectors_and_pick_case".to_string(),
                    ok: false,
                    detail: "picked case is not an object".to_string(),
                }],
            );
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
            std::process::exit(1);
        }
    }

    checks.push(Check {
        name: "TODO_parse_verify_derive".to_string(),
        ok: false,
        detail: "Stage163 skeleton: implement TLV+sig+HKDF in next step".to_string(),
    });

    let out = Out::ok_placeholder(source, checks);
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
    std::process::exit(1);
}

fn load_root(args: &Cli) -> Result<(Value, Source), String> {
    if args.stdin {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("stdin read failed: {}", e))?;
        let root: Value = serde_json::from_str(&buf).map_err(|e| format!("stdin json parse failed: {}", e))?;
        let source = Source {
            kind: "stdin".to_string(),
            path: None,
            case_index: None,
        };
        return Ok((root, source));
    }

    if args.vectors.trim().is_empty() {
        return Err("--vectors is required unless --stdin".to_string());
    }

    let p = args.vectors.trim();
    let data = fs::read_to_string(p).map_err(|e| format!("cannot read vectors file '{}': {}", p, e))?;
    let root: Value = serde_json::from_str(&data).map_err(|e| format!("vectors json parse failed: {}", e))?;

    let source = Source {
        kind: "file".to_string(),
        path: Some(p.to_string()),
        case_index: Some(args.case_index),
    };
    Ok((root, source))
}
