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
    Response(Response)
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

    // validate that we are indeed a conversation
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
                let step = ThreadStep::Choice(parse_choice(tokens, i)?);
                current_conversation.thread.push(step);
            }
            TokenKind::End { effects } => {
                current_conversation.end_effects = effects.clone();
                *i += 1;
                return Ok(current_conversation);
            }
            TokenKind::Header { .. }=> {
                return Err(ParseError { 
                    line_number: tokens[*i].line_number, 
                    message: format!("new conversation started before {:?}", tokens[*i].kind) })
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

fn parse_choice(tokens: &[Token], i: &mut usize) -> Result<Choice, ParseError> {

    let mut parent_indent = 0;
    let choice_line = tokens[*i].line_number;

    //validate that we are indeed a choice and grab the parent indent
    match &tokens[*i].kind {
        TokenKind::Choice => {
            parent_indent = tokens[*i].indent;
            *i += 1;
        }
        _ => return Err(ParseError {
            line_number: tokens[*i].line_number,
            message: "Expected choice but found none".to_string(),
        }),
    };

    //Parse branches
    if *i >= tokens.len() {
        return Err(ParseError {
            line_number: choice_line,
            message: "Expected first branch".to_string(),
        });
    }
    let branch_a = parse_branch(tokens, i, parent_indent)?;

    if *i >= tokens.len() {
        return Err(ParseError {
            line_number: choice_line,
            message: "Expected second branch".to_string(),
        });
    }
    let branch_b = parse_branch(tokens, i, parent_indent)?;
    //make sure only 2 options
    if let Some(token) = tokens.get(*i) {
        if matches!(&token.kind, TokenKind::Reply { .. }) && token.indent > parent_indent {
            return Err(ParseError {
                line_number: tokens[*i].line_number,
                message: "A choice can only have 2 options".to_string() })
        }
    }
    Ok(Choice {
        line_number: choice_line,
        branch_a,
        branch_b,
    })
}

fn parse_branch(tokens: &[Token], i: &mut usize, parent_indent: usize) -> Result<Branch, ParseError> {

    let mut current_branch = Branch {
        label : String::new(),
        line_number : 0,
        lines : Vec::new(),
        ending : Ending::Rejoin { effects: String::new() },
    };
    let mut option_indent = 0;

    //validate that we are indeed a reply
    if tokens[*i].indent <= parent_indent {
        return Err(ParseError { 
            line_number: tokens[*i].line_number,
            message: "No indented option found".to_string() })
    }
    match &tokens[*i].kind {
        TokenKind::Reply { label } => {
            current_branch.label = label.clone();
            current_branch.line_number = tokens[*i].line_number;
            option_indent = tokens[*i].indent;
            *i += 1;
        },
        _ => return Err(ParseError {
            line_number: tokens[*i].line_number,
            message: format!("unexpected {:?}", tokens[*i].kind)
        }),
    };

    //loop branch
    while *i < tokens.len() {
        if tokens[*i].indent <= option_indent {
            //new option, close branch and return
            return Ok(current_branch);
        } else {
            match &tokens[*i].kind {
                TokenKind::SpeakerLine { speaker_name, text } => {
                    let branch_line = BranchLine::Line(Line {
                        speaker: speaker_name.clone(),
                        text: text.clone(),
                        line_number: tokens[*i].line_number,
                    });
                    current_branch.lines.push(branch_line);
                    *i += 1;

                }
                TokenKind::Reply { label } => {
                    let branch_line = BranchLine::Response(Response { 
                        line_number: tokens[*i].line_number, 
                        text: label.clone()
                    });
                    current_branch.lines.push(branch_line);
                    *i += 1;
                }
                TokenKind::Then { effects } => {
                    current_branch.ending = Ending::Rejoin { effects: effects.to_string() };
                    *i += 1;

                    //check nothing else past here
                    if let Some(token) = tokens.get(*i) {
                        if token.indent > option_indent {
                            return Err(ParseError {
                                line_number: tokens[*i].line_number,
                                message: format!("unexpected token after {:?}", tokens[*i].kind)})
                        }
                        
                    }

                    return Ok(current_branch);
                }
                TokenKind::Exit { effects } => {
                    current_branch.ending = Ending::Exit { effects: effects.to_string() };
                    *i += 1;

                    //check nothing else past here
                    if let Some(token) = tokens.get(*i) {
                        if token.indent > option_indent {
                            return Err(ParseError {
                                line_number: tokens[*i].line_number,
                                message: format!("unexpected token after {:?}", tokens[*i].kind)})
                        }
                        
                    }

                    return Ok(current_branch);
                }
                TokenKind::Choice => {
                    return Err(ParseError {
                    line_number: tokens[*i].line_number,
                    message: "Cannot nest choice in an existing choice".to_string()})
                }
                _ => {
                    return Err(ParseError {
                    line_number: tokens[*i].line_number,
                    message: format!("unexpected {:?}", tokens[*i].kind)})
                }
            }
        }
        
    }


    Ok(current_branch)
}
