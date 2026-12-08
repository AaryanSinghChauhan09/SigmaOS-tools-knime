#![forbid(unsafe_code)]
//! SigmaOS-tools-knime — node pipeline execution CLI.
//!
//! Commands:
//!   run <spec-file> <data-file>
//!        spec lines: `minmax <min> <max>` or `filter <thr> <gt|le>`
//!        data file: one f64 per line; prints pipeline output
//!   spec <spec-file>   validate spec without running

use std::process::ExitCode;
use SigmaOS_tools_knime::{FilterNode, KnimePipeline, MinMaxNormalizationNode};

fn build_pipeline(path: &str) -> Result<KnimePipeline, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut pipe = KnimePipeline::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        match it.next() {
            Some("minmax") => {
                let (Some(a), Some(b)) = (it.next(), it.next()) else {
                    return Err(format!("line {}: minmax needs <min> <max>", i + 1));
                };
                let (Ok(min), Ok(max)) = (a.parse::<f64>(), b.parse::<f64>()) else {
                    return Err(format!("line {}: bad minmax numbers", i + 1));
                };
                pipe.add_node(MinMaxNormalizationNode {
                    min_target: min,
                    max_target: max,
                });
            }
            Some("filter") => {
                let (Some(t), Some(k)) = (it.next(), it.next()) else {
                    return Err(format!("line {}: filter needs <thr> <gt|le>", i + 1));
                };
                let Ok(threshold) = t.parse::<f64>() else {
                    return Err(format!("line {}: bad threshold", i + 1));
                };
                let keep_greater = match k {
                    "gt" => true,
                    "le" => false,
                    _ => return Err(format!("line {}: keep must be gt or le", i + 1)),
                };
                pipe.add_node(FilterNode {
                    threshold,
                    keep_greater,
                });
            }
            other => return Err(format!("line {}: unknown node: {other:?}", i + 1)),
        }
    }
    Ok(pipe)
}

fn read_data(path: &str) -> Result<Vec<f64>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut out = Vec::new();
    for (i, l) in text.lines().enumerate() {
        let l = l.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        match l.parse::<f64>() {
            Ok(v) => out.push(v),
            Err(_) => return Err(format!("{}:{}: not a number: {l:?}", path, i + 1)),
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 || (args[0] != "run" && args[0] != "spec") {
        eprintln!("usage: knime run|spec <spec-file> [data-file]");
        return ExitCode::from(2);
    }
    let pipe = match build_pipeline(&args[1]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    if args[0] == "spec" {
        println!("pipeline OK");
        return ExitCode::SUCCESS;
    }
    if args.len() < 3 {
        eprintln!("run needs a data file");
        return ExitCode::from(2);
    }
    let data = match read_data(&args[2]) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    for v in pipe.execute(&data) {
        println!("{v}");
    }
    ExitCode::SUCCESS
}
