

#[derive(Debug, PartialEq)]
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
#[derive(Debug, PartialEq)]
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
    use super::*;
    use crate::tokenizer::TokenKind;

    #[test]
    fn blank_line() {
        let token = tokenize_line("   ", 1);
        assert_eq!(token.kind, TokenKind::Blank);
    }
    #[test]
    fn blank_line_empty() {
        let token = tokenize_line("", 1);
        assert_eq!(token.kind, TokenKind::Blank);
    }
    #[test]
    fn choice_line() {
        assert_eq!(tokenize_line("choice", 1).kind, TokenKind::Choice);
    }

    #[test]
    fn header_line() {
        assert_eq!(
            tokenize_line("conv halvard_welcome", 1).kind,
            TokenKind::Header { name: "halvard_welcome".into() }
        );
    }

    #[test]
    fn speaker_line() {
        assert_eq!(
            tokenize_line("HALVARD: Hello!", 1).kind,
            TokenKind::SpeakerLine { speaker_name: "HALVARD".into(), text: "Hello!".into() }
        );
    }

    #[test]
    fn reply_line() {
        assert_eq!(
            tokenize_line("> \"Hello!\"", 1).kind,
            TokenKind::Reply { label: "Hello!".into() }
        );
    }

    #[test]
    fn bare_exit() {
        assert_eq!(tokenize_line("exit", 1).kind, TokenKind::Exit { effects: String::new() });
    }

    #[test]
    fn exit_with_effects() {
        assert_eq!(
            tokenize_line("exit: unlock door", 1).kind,
            TokenKind::Exit { effects: "unlock door".into() }
        );
    }

    #[test]
    fn then_line() {
        assert_eq!(
            tokenize_line("then: next_scene", 1).kind,
            TokenKind::Then { effects: "next_scene".into() }
        );
    }

    #[test]
    fn end_line() {
        assert_eq!(
            tokenize_line("end: set flag", 1).kind,
            TokenKind::End { effects: "set flag".into() }
        );
    }

    #[test]
    fn comment_line() {
        assert_eq!(
            tokenize_line("# a comment", 1).kind,
            TokenKind::Comment { value: "a comment".into() }
        );
    }

    #[test]
    fn lowercase_speaker_is_unknown() {
        assert!(matches!(tokenize_line("halvard: hello", 1).kind, TokenKind::Unknown { .. }));
    }

    #[test]
    fn speaker_text_keeps_extra_colons() {
        assert_eq!(
            tokenize_line("HALVARD: Note: locked", 1).kind,
            TokenKind::SpeakerLine { speaker_name: "HALVARD".into(), text: "Note: locked".into() }
        );
    }

    #[test]
    fn underscore_speaker_allowed() {
        assert_eq!(
            tokenize_line("HALVARD_GUARD: hello", 1).kind,
            TokenKind::SpeakerLine { speaker_name: "HALVARD_GUARD".into(), text: "hello".into() }
        );
    }

    #[test]
    fn digit_first_speaker_is_unknown() {
        assert!(matches!(tokenize_line("1HALVARD: hello", 1).kind, TokenKind::Unknown { .. }));
    }

    #[test]
    fn empty_speaker_is_unknown() {
        assert!(matches!(tokenize_line(": nobody", 1).kind, TokenKind::Unknown { .. }));
    }

    #[test]
    fn reply_without_quotes_is_unknown() {
        assert!(matches!(tokenize_line("> hello", 1).kind, TokenKind::Unknown { .. }));
    }

    #[test]
    fn reply_unclosed_quote_is_unknown() {
        assert!(matches!(tokenize_line("> \"hello", 1).kind, TokenKind::Unknown { .. }));
    }

    #[test]
    fn choice_with_extra_words_is_unknown() {
        assert!(matches!(tokenize_line("choice extra", 1).kind, TokenKind::Unknown { .. }));
    }

    #[test]
    fn convince_is_not_a_header() {
        assert!(matches!(tokenize_line("convince halvard", 1).kind, TokenKind::Unknown { .. }));
    }

    #[test]
    fn comment_with_colon_is_comment() {
        assert_eq!(
            tokenize_line("# note: locked", 1).kind,
            TokenKind::Comment { value: "note: locked".into() }
        );
    }

    #[test]
    fn indent_is_counted() {
        assert_eq!(tokenize_line("    choice", 1).indent, 4);
    }

    #[test]
    fn line_number_is_kept() {
        assert_eq!(tokenize_line("choice", 42).line_number, 42);
    }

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