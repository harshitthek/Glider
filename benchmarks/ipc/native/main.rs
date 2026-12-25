//! Release-only benchmark entry point. windows.ps1 builds a disposable copy of
//! the project using this file instead of the application entry point.
#![allow(dead_code)]

mod gesture;
mod input;
mod lifecycle;
mod output;
mod runtime;
mod fixtures;
mod wire;

use runtime::Snapshot;
use serde_json::Value;
use std::{io::Write, sync::Mutex, time::Instant};
use tauri::{ipc::{InvokeResponseBody, Response}, AppHandle, State};

#[derive(Default)]
struct Block {
    previous: Option<String>,
    metrics: Vec<(usize, u64)>,
}

struct Replay {
    cases: Vec<(&'static str, Vec<Snapshot>)>,
    block: Mutex<Block>,
}

#[tauri::command]
fn corpus(state: State<'_, Replay>) -> Vec<(&'static str, Vec<Snapshot>)> {
    state.cases.clone()
}

#[tauri::command]
fn sample(state: State<'_, Replay>, scenario: usize, index: usize, codec: String)
    -> Result<Response, String>
{
    let frame = state.cases.get(scenario).and_then(|(_, frames)| frames.get(index))
        .ok_or("unknown replay frame")?;
    let mut block = state.block.lock().unwrap();
    let start = Instant::now();
    let view = frame.clone();
    let (bytes, body) = match codec.as_str() {
        "json" | "unchanged" => {
            let mut json = serde_json::to_string(&view).map_err(|e| e.to_string())?;
            if codec == "unchanged" {
                if block.previous.as_ref() == Some(&json) {
                    json = "null".into();
                } else {
                    block.previous = Some(json.clone());
                }
            }
            (json.len(), InvokeResponseBody::Json(json))
        }
        "msgpack" | "protobuf" => {
            // Projection into a dynamic value is part of the measured cost.
            let value = serde_json::to_value(&view).map_err(|e| e.to_string())?;
            let bytes = if codec == "msgpack" {
                let mut out = Vec::new();
                wire::msgpack(&mut out, &value);
                out
            } else { wire::protobuf(&value) };
            (bytes.len(), InvokeResponseBody::Raw(bytes))
        }
        _ => return Err("unknown encoding".into()),
    };
    let nanos = start.elapsed().as_nanos() as u64;
    block.metrics.push((bytes, nanos));
    Ok(Response::new(body))
}

#[tauri::command]
fn drain(state: State<'_, Replay>) -> Vec<(usize, u64)> {
    let mut block = state.block.lock().unwrap();
    std::mem::take(&mut *block).metrics
}

#[tauri::command]
fn record(mut row: Value) {
    if row["event"] == "environment" {
        row["webview_version"] = Value::String(tauri::webview_version().expect("WebView2 version"));
    }
    println!("GLISCOR_BENCH {row}");
    std::io::stdout().flush().unwrap();
}

#[tauri::command]
fn finish(app: AppHandle, success: bool) {
    app.exit(if success { 0 } else { 1 });
}

fn main() {
    wire::check_reference();
    tauri::Builder::default()
        .manage(Replay { cases: fixtures::cases(), block: Mutex::default() })
        .invoke_handler(tauri::generate_handler![corpus, sample, drain, record, finish])
        .run(tauri::generate_context!())
        .expect("benchmark WebView failed");
}
