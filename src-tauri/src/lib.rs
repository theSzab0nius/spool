mod tokenizer;
use tokenizer::tokenize_line;
mod parser;
use parser::parse;

// build the dialoge string
#[tauri::command]
fn build (source: &str) -> String {

    let mut tokens = Vec::new();

    for (i, line) in source.lines().enumerate() {
        tokens.push(tokenize_line(line, i + 1));
    }

    let mut AST = parse(tokens);
    format!("{:#?}", AST)
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![build])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}