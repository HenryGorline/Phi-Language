use std::collections::HashMap;
use crate::{token::Token};

pub enum ParseResult {
    Ok(Token, usize),
    Err(String),
}

pub trait ParserRule{
    fn parse(&self, input: &[Token], pos: usize) -> ParseResult;
    fn name(&self) -> &str;
}
pub struct LiteralRule{
    token_type: String,
    name: String,
}

impl LiteralRule {
    pub fn new(name: String, token_type: String) -> LiteralRule {
        LiteralRule { token_type, name }
    }
}
impl ParserRule for LiteralRule {

    fn parse(&self, input: &[Token], pos: usize) -> ParseResult {
        if pos < input.len() && input[pos].token_type == self.token_type {
            ParseResult::Ok(input[pos].clone(), pos + 1)
        } else {
            ParseResult::Err(format!("Expected token '{}' at position {}", self.token_type, pos))
        }
    }
    fn name(&self) -> &str {
        &self.name
    }
}
pub struct SequenceRule {
    rules: Vec<Box<dyn ParserRule>>,
    name: String,
}

impl SequenceRule {
    pub fn new(name: String, rules: Vec<Box<dyn ParserRule>>) -> SequenceRule {
        SequenceRule { rules, name }
    }
}
impl ParserRule for SequenceRule {
    
    fn parse(&self, input: &[Token], pos: usize) -> ParseResult {
        let mut current_pos = pos;
        let mut result_tokens = Vec::new();
        for rule in &self.rules {
            match rule.parse(input, current_pos) {
                ParseResult::Ok(token, new_pos) => {
                    result_tokens.push(token);
                    current_pos = new_pos;
                }
                ParseResult::Err(msg) => {
                    return ParseResult::Err(msg);
                }
            }
        }
        // Create a combined token for the sequence
        let combined_value = result_tokens.iter()
            .filter_map(|t| t.value.clone())
            .collect::<Vec<_>>()
            .join(" ");
        ParseResult::Ok(Token::new(self.name.clone(), combined_value), current_pos)
    }

    fn name(&self) -> &str {
        &self.name
    }
}

pub struct ChoiceRule {
    rules: Vec<Box<dyn ParserRule>>,
    name: String,
}
impl ChoiceRule {
    pub fn new(name: String, rules: Vec<Box<dyn ParserRule>>) -> ChoiceRule {
        ChoiceRule { rules, name }
    }
}
impl ParserRule for ChoiceRule {
    fn parse(&self, input: &[Token], pos: usize) -> ParseResult {
        for rule in &self.rules {
            match rule.parse(input, pos) {
                ParseResult::Ok(value, new_pos) => {
                    return ParseResult::Ok(value, new_pos);
                }
                ParseResult::Err(_) => {
                    continue;
                }
            }
        }
        ParseResult::Err(format!("No choice matched at position {}", pos))
    }

    fn name(&self) -> &str {
        &self.name
    }
}

pub struct ZeroOrMoreRule {
    rule: Box<dyn ParserRule>,
    name: String,
}
impl ZeroOrMoreRule {
    pub fn new(name: String, rule: Box<dyn ParserRule>) -> ZeroOrMoreRule {
        ZeroOrMoreRule { rule, name }
    }
}
impl ParserRule for ZeroOrMoreRule {
    fn parse(&self, input: &[Token], pos: usize) -> ParseResult {
        let mut current_pos = pos;
        let mut result_tokens = Vec::new();
        
        loop {
            match self.rule.parse(input, current_pos) {
                ParseResult::Ok(token, new_pos) => {
                    result_tokens.push(token);
                    current_pos = new_pos;
                }
                ParseResult::Err(_) => {
                    break;
                }
            }
        }
        
        // Create a combined token for the zero or more matches
        let combined_value = result_tokens.iter()
            .filter_map(|t| t.value.clone())
            .collect::<Vec<_>>()
            .join(" ");
        ParseResult::Ok(Token::new(self.name.clone(), combined_value), current_pos)
    }

    fn name(&self) -> &str {
        &self.name
    }
}

pub struct OneOrMoreRule {
    rule: Box<dyn ParserRule>,
    name: String,
}
impl OneOrMoreRule {
    pub fn new(name: String, rule: Box<dyn ParserRule>) -> OneOrMoreRule {
        OneOrMoreRule { rule, name }
    }
}
impl ParserRule for OneOrMoreRule {
    fn parse(&self, input: &[Token], pos: usize) -> ParseResult {
        match self.rule.parse(input, pos) {
            ParseResult::Ok(first_token, first_pos) => {
                let mut current_pos = first_pos;
                let mut result_tokens = vec![first_token];
                loop {
                    match self.rule.parse(input, current_pos) {
                        ParseResult::Ok(token, new_pos) => {
                            result_tokens.push(token);
                            current_pos = new_pos;
                        }
                        ParseResult::Err(_) => {
                            break;
                        }
                    }
                }
                
                // Create a combined token for the one or more matches
                let combined_value = result_tokens.iter()
                    .filter_map(|t| t.value.clone())
                    .collect::<Vec<_>>()
                    .join(" ");
                ParseResult::Ok(Token::new(self.name.clone(), combined_value), current_pos)
            }
            ParseResult::Err(msg) => {
                ParseResult::Err(format!("Expected at least one match: {}", msg))
            }
        }
    }

    fn name(&self) -> &str {
        &self.name
    }
}

pub struct OptionalRule {
    rule: Box<dyn ParserRule>,
    name: String,
}
impl OptionalRule {
    pub fn new(name: String, rule: Box<dyn ParserRule>) -> OptionalRule {
        OptionalRule { rule, name }
    }
}

impl ParserRule for OptionalRule {
    fn parse(&self, input: &[Token], pos: usize) -> ParseResult {
        match self.rule.parse(input, pos) {
            ParseResult::Ok(token, new_pos) => {
                ParseResult::Ok(token, new_pos)
            }
            ParseResult::Err(_) => {
                ParseResult::Ok(Token::empty(self.name.clone()), pos)
            }
        }
    }

    fn name(&self) -> &str {
        &self.name
    }
}

pub struct Parser {
    pub rules: HashMap<String, Box<dyn ParserRule>>,
    pub root: String,
}

impl Parser {
    pub fn new(rules:HashMap<String,Box<dyn ParserRule>>,root:String) -> Parser {
        Parser {
            rules,
            root
        }
    }
    
    pub fn parse(&self, input: Vec<Token>) -> Result<Vec<Token>, String> {
        if let Some(start_rule) = self.rules.get(&self.root) {
            match start_rule.parse(&input, 0) {
                ParseResult::Ok(_, end_pos) => {
                    if end_pos == input.len() {
                        let mut tokens = Vec::new();
                        let mut current_pos = 0;
                        while current_pos < input.len() {
                            let mut matched = false;
                            for (rule_name, rule) in &self.rules {
                                if let ParseResult::Ok(token, new_pos) = rule.parse(&input, current_pos) {
                                    if new_pos > current_pos {
                                        tokens.push(Token::new(rule_name.clone(), 
                                            token.value.unwrap_or_else(|| "".to_string())));
                                        current_pos = new_pos;
                                        matched = true;
                                        break;
                                    }
                                }
                            }
                            if !matched {
                                return Err(format!("No rule matched at position {}", current_pos));
                            }
                        }
                        Ok(tokens)
                    } else {
                        Err(format!("Parsing stopped at position {}, but input has {} tokens", end_pos, input.len()))
                    }
                }
                ParseResult::Err(msg) => Err(msg),
            }
        } else {
            Err(format!("Start rule '{}' not found", self.root))
        }
    }
    
    pub fn literal(token_type: String) -> Box<dyn ParserRule> {
        Box::new(LiteralRule {
            name: format!("'{}'", token_type),
            token_type,
        })
    }
    
    pub fn sequence(rules: Vec<Box<dyn ParserRule>>) -> Box<dyn ParserRule> {
        let name = rules.iter().map(|r| r.name().to_string()).collect::<Vec<_>>().join(" ");
        Box::new(SequenceRule { rules, name })
    }
    
    pub fn choice(rules: Vec<Box<dyn ParserRule>>) -> Box<dyn ParserRule> {
        let name = rules.iter().map(|r| r.name().to_string()).collect::<Vec<_>>().join(" / ");
        Box::new(ChoiceRule { rules, name })
    }
    
    pub fn zero_or_more(rule: Box<dyn ParserRule>) -> Box<dyn ParserRule> {
        let name = format!("{}*", rule.name());
        Box::new(ZeroOrMoreRule { rule, name })
    }
    
    pub fn one_or_more(rule: Box<dyn ParserRule>) -> Box<dyn ParserRule> {
        let name = format!("{}+", rule.name());
        Box::new(OneOrMoreRule { rule, name })
    }
    
    pub fn optional(rule: Box<dyn ParserRule>) -> Box<dyn ParserRule> {
        let name = format!("{}?", rule.name());
        Box::new(OptionalRule { rule, name })
    }
}
