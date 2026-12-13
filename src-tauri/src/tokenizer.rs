

#[derive(Debug)]
pub enum TokenKind {
    Header {name: String},
    SpeakerLine {speaker_name: String, text: String},
    Choice,
    Reply {label: String},
    Exit {effects: String},
    Then {effects: String},
    End {effects: String},
    Blank,
    Comment {value: String},
    Unknown {raw: String}
}
#[derive(Debug)]
pub struct Token {
    pub line_number     : usize,
    pub indent          : usize,
    pub kind            : TokenKind,
}

pub const COMMENT: &str = "#";

fn is_name(name: &str) -> bool {

    if name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && name.chars().all(|c| c == '_' || c.is_ascii_uppercase() || c.is_ascii_digit()) {
        return true
    }
    
    false
}

// tokenize the line
pub fn tokenize_line(line: &str, line_number: usize) -> Token {

    //calculate indent
    let line_length = line.len();
    let line_no_indent = line.trim_start().len();

    let indent = line_length - line_no_indent;

    //figure out token kind in priority order
    let line_trimmed = line.trim();

    let kind = 
    //blank
    if line_trimmed.is_empty() {
        TokenKind::Blank
    }
    //choice
    else if line_trimmed == "choice" {
        TokenKind::Choice
    }
    //bare exit
    else if line_trimmed == "exit" {
        TokenKind::Exit { effects: String::new() }
    }
    //header
    else if let Some(rest) = line_trimmed.strip_prefix("conv ") {
        TokenKind::Header { name: rest.trim_start().to_string()}
    }
    //reply
    else if let Some(rest) = line_trimmed.strip_prefix(">") {
        //check if it is enclosed in ""
        if let Some(checked_enclosed) = rest.trim_start().strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            TokenKind::Reply { label: checked_enclosed.to_string() }
        } else {
            TokenKind::Unknown { raw: line_trimmed.to_string() }
        }
    }
    //comment
    else if let Some(rest) = line_trimmed.strip_prefix(COMMENT) {
        TokenKind::Comment { value: rest.trim_start().to_string() }
    }
    //colon branch
    else if let Some((key, value)) = line_trimmed.split_once(':') {
        match key.trim() {
            "exit" => TokenKind::Exit { effects: value.trim_start().to_string() },
            "then" => TokenKind::Then { effects: value.trim_start().to_string() },
            "end"  => TokenKind::End { effects: value.trim_start().to_string() },
            name if is_name(name) => TokenKind::SpeakerLine { speaker_name: name.to_string(), text: value.trim_start().to_string() },
            _      => TokenKind::Unknown { raw: line_trimmed.to_string() }
        }
    }
    //unknown
    else {
        TokenKind::Unknown { raw: line_trimmed.to_string() }
    };

    Token {line_number, indent, kind}
}

#[cfg(test)]
mod tests {
    use super::{tokenize_line, TokenKind};

    #[test]
    fn speaker_name_must_start_with_an_uppercase_letter() {
        for line in ["1ALICE: hello", "_ALICE: hello", ": hello", "Alice: hello"] {
            assert!(matches!(tokenize_line(line, 1).kind, TokenKind::Unknown { .. }), "{line}");
        }

        assert!(matches!(
            tokenize_line(" ALICE_2 : hello", 1).kind,
            TokenKind::SpeakerLine { speaker_name, text }
                if speaker_name == "ALICE_2" && text == "hello"
        ));
    }
}