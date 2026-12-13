use crate::tokenizer::TokenKind;
use crate::tokenizer::Token;

#[derive(Debug, PartialEq)]
pub enum Ending {
    Rejoin {effects: String},
    Exit {effects: String}
}

#[derive(Debug, PartialEq)]
pub enum ThreadStep {
    Line(Line),
    Response(Response),
    Choice(Choice)
}

#[derive(Debug, PartialEq)]
pub enum BranchLine {
    Line(Line),
    Response(Response),
}

#[derive(Debug, PartialEq)]
pub struct Choice {
    pub line_number : usize,
    pub branch_a : Branch,
    pub branch_b : Branch
}

#[derive(Debug, PartialEq)]
pub struct Response {
    pub line_number : usize,
    pub text : String
}

#[derive(Debug, PartialEq)]
pub struct Line {
    pub speaker : String,
    pub text : String,
    pub line_number: usize
}

#[derive(Debug, PartialEq)]
pub struct Conversation {
    pub name : String,
    pub line_number : usize,
    pub thread : Vec<ThreadStep>,
    pub end_effects : String
}

#[derive(Debug, PartialEq)]
pub struct Branch {
    pub label : String,
    pub line_number : usize,
    pub lines : Vec<BranchLine>,
    pub ending : Ending
}

#[derive(Debug, PartialEq)]
pub struct ParseError {
    pub line_number : usize,
    pub message : String
}

pub fn parse(tokens: Vec<Token>) -> Result<Vec<Conversation>, ParseError> {

    // strip out blanks and comments
    let tokens: Vec<Token> = tokens
        .into_iter()
        .filter(|token| !matches!(&token.kind, TokenKind::Blank | TokenKind::Comment { .. }))
        .collect();

    let mut i = 0;
    let mut conversations: Vec<Conversation> = Vec::new();

    while i < tokens.len() {
        conversations.push(parse_conversation(&tokens, &mut i)?);
    }

    Ok(conversations)
}

fn parse_conversation(tokens: &[Token], i: &mut usize) -> Result<Conversation, ParseError> {

    let name = match &tokens[*i].kind {
        TokenKind::Header { name } => name.clone(),
        _ => return Err(ParseError {
            line_number: tokens[*i].line_number,
            message: "Expected header but found none".to_string(),
        }),
    };
    let mut current_conversation = Conversation {
        name,
        line_number: tokens[*i].line_number,
        thread: Vec::new(),
        end_effects: String::new(),
    };
    *i += 1;

    while *i < tokens.len() {

        match &tokens[*i].kind {
            TokenKind::SpeakerLine { speaker_name, text } => {
                let step = ThreadStep::Line(Line {
                    speaker: speaker_name.clone(),
                    text: text.clone(),
                    line_number: tokens[*i].line_number,
                });

                current_conversation.thread.push(step);

                *i += 1;
            }
            TokenKind::Reply { label } => {
                if *i < 2 {
                    return Err(ParseError { 
                        line_number: tokens[*i].line_number,
                        message: "Reply cannot be standalone".to_string() })
                }
                if !matches!(&tokens[*i - 1].kind, TokenKind::SpeakerLine { .. }) {
                    return Err(ParseError { 
                        line_number: tokens[*i].line_number,
                        message: "Reply cannot be standalone".to_string() })
                }
                    
                let step = ThreadStep::Response(Response {
                    line_number: tokens[*i].line_number,
                    text: label.clone(),
                });

                current_conversation.thread.push(step);

                *i += 1;
            }
            TokenKind::Choice => {
                return Err(ParseError { 
                    line_number: tokens[*i].line_number,
                    message: format!("token not handled: {:?}", tokens[*i].kind) })
            }
            TokenKind::End { effects } => {
                current_conversation.end_effects = effects.clone();
                *i += 1;
                return Ok(current_conversation);
            }
            TokenKind::Header {name}=> {
                return Err(ParseError { 
                    line_number: tokens[*i].line_number, 
                    message: format!("unexpected {:?}", tokens[*i].kind) })
            }
            _ =>    {     
            return Err(ParseError {
                line_number: tokens[*i].line_number,
                message: format!("unexpected {:?}", tokens[*i].kind),
            });
            }
        }

    }

    Err(ParseError {
        line_number: current_conversation.line_number,
        message: "Missing end statement".to_string(),
    })
}
