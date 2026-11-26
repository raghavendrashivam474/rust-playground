use crate::vm::OpCode;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Eq,
    LParen,
    RParen,
    Print,
}

pub fn compile(source: &str) -> Result<Vec<OpCode>, String> {
    let tokens = tokenize(source)?;
    if tokens.is_empty() {
        return Ok(Vec::new());
    }

    let mut parser = Parser {
        tokens,
        pos: 0,
        code: Vec::new(),
    };
    parser.parse_statement()?;

    if parser.pos < parser.tokens.len() {
        return Err(format!("Unexpected token: {:?}", parser.tokens[parser.pos]));
    }
    Ok(parser.code)
}

fn tokenize(src: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        match chars[i] {
            c if c.is_whitespace() => i += 1,
            '+' => { tokens.push(Token::Plus); i += 1; }
            '-' => { tokens.push(Token::Minus); i += 1; }
            '*' => { tokens.push(Token::Star); i += 1; }
            '/' => { tokens.push(Token::Slash); i += 1; }
            '^' => { tokens.push(Token::Caret); i += 1; }
            '=' => { tokens.push(Token::Eq); i += 1; }
            '(' => { tokens.push(Token::LParen); i += 1; }
            ')' => { tokens.push(Token::RParen); i += 1; }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let num_str: String = chars[start..i].iter().collect();
                let num = num_str.parse::<f64>().map_err(|_| format!("Invalid number '{}'", num_str))?;
                tokens.push(Token::Number(num));
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                if ident == "print" {
                    tokens.push(Token::Print);
                } else {
                    tokens.push(Token::Ident(ident));
                }
            }
            other => return Err(format!("Unexpected character '{}'", other)),
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    code: Vec<OpCode>,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        tok
    }

    fn parse_statement(&mut self) -> Result<(), String> {
        if self.peek() == Some(&Token::Print) {
            self.advance();
            self.parse_expr()?;
            self.code.push(OpCode::Print);
            return Ok(());
        }

        if let Some(Token::Ident(name)) = self.peek().cloned() {
            if self.tokens.get(self.pos + 1) == Some(&Token::Eq) {
                self.advance(); // consume ident
                self.advance(); // consume '='
                self.parse_expr()?;
                self.code.push(OpCode::Store(name));
                return Ok(());
            }
        }

        self.parse_expr()
    }

    fn parse_expr(&mut self) -> Result<(), String> {
        self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.advance();
                    self.parse_term()?;
                    self.code.push(OpCode::Add);
                }
                Token::Minus => {
                    self.advance();
                    self.parse_term()?;
                    self.code.push(OpCode::Sub);
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_term(&mut self) -> Result<(), String> {
        self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.advance();
                    self.parse_power()?;
                    self.code.push(OpCode::Mul);
                }
                Token::Slash => {
                    self.advance();
                    self.parse_power()?;
                    self.code.push(OpCode::Div);
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_power(&mut self) -> Result<(), String> {
        self.parse_primary()?;
        if self.peek() == Some(&Token::Caret) {
            self.advance();
            self.parse_power()?;
            self.code.push(OpCode::Pow);
        }
        Ok(())
    }

    fn parse_primary(&mut self) -> Result<(), String> {
        match self.advance() {
            Some(Token::Number(n)) => {
                self.code.push(OpCode::Push(n));
                Ok(())
            }
            Some(Token::Ident(name)) => {
                self.code.push(OpCode::Load(name));
                Ok(())
            }
            Some(Token::Minus) => {
                self.code.push(OpCode::Push(0.0));
                self.parse_primary()?;
                self.code.push(OpCode::Sub);
                Ok(())
            }
            Some(Token::LParen) => {
                self.parse_expr()?;
                if self.advance() != Some(Token::RParen) {
                    return Err("Expected closing ')'".into());
                }
                Ok(())
            }
            other => Err(format!("Expected expression, found {:?}", other)),
        }
    }
}
