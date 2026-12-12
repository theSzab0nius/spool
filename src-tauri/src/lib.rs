      
      
    //tokenize the source, create an array of objects, index = line count,
    // store type, id (A/B/C..etc) and value
    //type = text/choice/terminate/meta
    //id = empty unless its a terminate/ reentry
    //value = empty or the line itself
        
    //rip out the meta entries and store them seperatly with ids to link back

    //generate conv_id
    //compress meta into conv_meta

    //compress the source into conv_source

    //construct out

enum TokenKind {
    ConvHeader,
    ConvSpeakerLine,
    ConvChoice,
    ConvOption,
    ConvExit,
    ConvThen,
    ConvEnd,
    ConvBlank,
    ConvComment,
    ConvUnknown
}

struct Token {
    line_number     : u32,
    indent          : u32,
    kind            : TokenKind,
}

// tokenize the line
#[tauri::command]
fn tokenize (line: &str) -> Token {


    let T = Token {line_number: 0, indent: 0, kind: TokenKind::ConvHeader};
    T
}


// build the dialoge string
#[tauri::command]
fn build (source: &str) -> String {

    let mut conv_id = String::new();
    let mut conv_source = String::new();
    let mut conv_meta = String::new();

    let mut out = String::new();

    for line in source.lines() {

    }

    out
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![build])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

