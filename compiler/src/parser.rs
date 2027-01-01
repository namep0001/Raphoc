use crate::lexer::{Token, TokenKind};

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Import(String),
    Class { name: String, base: Option<String>, interfaces: Vec<String>, members: Vec<Member> },
    Struct { name: String, interfaces: Vec<String>, members: Vec<Member> },
    Interface { name: String, base: Option<String>, members: Vec<Member> },
    Function(Function),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Member {
    Field { name: String, ty: String, initializer: Option<Expr> },
    Method(Function),
    Constructor { parameters: Vec<Parameter>, body: Vec<Statement> },
    Property { name: String, ty: String, has_get: bool, has_set: bool },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub return_type: String,
    pub parameters: Vec<Parameter>,
    pub body: Vec<Statement>,
    pub line: usize,
    pub column: usize,
    pub is_static: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub ty: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Block(Vec<Statement>),
    Return(Option<Expr>),
    Variable { name: String, ty: String, initializer: Option<Expr> },
    If { condition: Expr, then_branch: Box<Statement>, else_branch: Option<Box<Statement>> },
    While { condition: Expr, body: Box<Statement> },
    DoWhile { body: Box<Statement>, condition: Expr },
    For { initializer: Option<Box<Statement>>, condition: Option<Expr>, increment: Option<Expr>, body: Box<Statement> },
    Break,
    Continue,
    Expression(Expr),
    Located { statement: Box<Statement>, line: usize, column: usize },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Name(String),
    Number(String),
    String(String),
    Character(String),
    Boolean(bool),
    Null,
    This,
    New { ty: String, arguments: Vec<Expr> },
    Unary { operator: String, operand: Box<Expr> },
    Binary { left: Box<Expr>, operator: String, right: Box<Expr> },
    Conditional { condition: Box<Expr>, when_true: Box<Expr>, when_false: Box<Expr> },
    Member { object: Box<Expr>, name: String },
    Call { callee: Box<Expr>, arguments: Vec<Expr> },
    Group(Box<Expr>),
    Array(Vec<Expr>),
    Index { target: Box<Expr>, index: Box<Expr> },
    Located { expression: Box<Expr>, line: usize, column: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self { Self { tokens, current: 0 } }

    fn peek(&self) -> Option<&Token> { self.tokens.get(self.current) }
    fn peek_n(&self, offset: usize) -> Option<&Token> { self.tokens.get(self.current + offset) }
    fn previous(&self) -> &Token { &self.tokens[self.current - 1] }
    fn at_end(&self) -> bool { self.current >= self.tokens.len() }

    fn error(&self, message: impl Into<String>) -> ParseError {
        let (line, column) = self.peek().map(|t| (t.line, t.column)).unwrap_or_else(|| {
            self.tokens.last().map(|t| (t.line, t.column + t.lexeme.chars().count())).unwrap_or((1, 1))
        });
        ParseError { message: message.into(), line, column }
    }

    fn advance(&mut self) -> Option<Token> {
        if self.at_end() { None } else {
            self.current += 1;
            Some(self.tokens[self.current - 1].clone())
        }
    }

    fn check_symbol(&self, symbol: &str) -> bool {
        self.peek().is_some_and(|t| {
            t.kind == TokenKind::Symbol && (
                t.lexeme == symbol ||
                (symbol == ";" && t.lexeme == "؛") ||
                (symbol == "," && t.lexeme == "،")
            )
        })
    }

    fn check_keyword(&self, keyword: &'static str) -> bool {
        self.peek().is_some_and(|t| t.kind == TokenKind::Keyword(keyword))
    }

    fn take_symbol(&mut self, symbol: &str) -> bool {
        if self.check_symbol(symbol) { self.advance(); true } else { false }
    }

    fn take_keyword(&mut self, keyword: &'static str) -> bool {
        if self.check_keyword(keyword) { self.advance(); true } else { false }
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<(), ParseError> {
        if self.take_symbol(symbol) { Ok(()) } else { Err(self.error(format!("نشان «{symbol}» در اینجا لازم است"))) }
    }

    fn expect_identifier(&mut self) -> Result<String, ParseError> {
        if self.peek().is_some_and(|t| t.kind == TokenKind::Identifier) {
            Ok(self.advance().unwrap().lexeme)
        } else { Err(self.error("نامی در اینجا لازم است")) }
    }

    fn parse_type(&mut self) -> Result<String, ParseError> {
        let mut ty = if let Some(token) = self.peek() {
            if token.kind == TokenKind::Identifier {
                self.advance().unwrap().lexeme
            } else if let TokenKind::Keyword(name) = token.kind {
                if matches!(name, "void" | "int" | "float" | "double" | "string" | "char" | "bool" | "var") {
                    self.advance();
                    name.to_string()
                } else {
                    return Err(self.error("نام گونه در اینجا لازم است"));
                }
            } else {
                return Err(self.error("نام گونه در اینجا لازم است"));
            }
        } else {
            return Err(self.error("نام گونه در اینجا لازم است"));
        };
        while self.take_symbol("[") {
            self.expect_symbol("]")?;
            ty.push_str("[]");
        }
        Ok(ty)
    }

    fn skip_modifiers(&mut self) -> (bool, bool) {
        let mut is_static = false;
        let mut restricted_visibility = false;
        while self.check_keyword("public") || self.check_keyword("private") ||
              self.check_keyword("protected") || self.check_keyword("static") {
            if self.check_keyword("static") { is_static = true; }
            if self.check_keyword("private") || self.check_keyword("protected") {
                restricted_visibility = true;
            }
            self.advance();
        }
        (is_static, restricted_visibility)
    }

    pub fn parse_program(mut self) -> Result<Program, ParseError> {
        let mut items = Vec::new();
        while !self.at_end() {
            let (is_static, restricted_visibility) = self.skip_modifiers();
            if restricted_visibility {
                return Err(self.error("دسترسی private و protected تا زمان پیاده‌سازی کنترل دسترسی پشتیبانی نمی‌شود"));
            }
            if is_static {
                return Err(self.error("تعدیل‌گر static فقط برای روش‌های رده‌ای پشتیبانی می‌شود"));
            }
            if self.take_keyword("using") {
                if self.peek().is_some_and(|t| t.kind == TokenKind::Identifier && t.lexeme == "از") {
                    self.advance();
                }
                let mut path = self.expect_identifier()?;
                while self.take_symbol(".") { path.push('.'); path.push_str(&self.expect_identifier()?); }
                self.expect_symbol(";")?;
                items.push(Item::Import(path));
            } else if self.take_keyword("class") {
                items.push(self.parse_type_declaration("class")?);
            } else if self.take_keyword("struct") {
                items.push(self.parse_type_declaration("struct")?);
            } else if self.take_keyword("interface") {
                items.push(self.parse_type_declaration("interface")?);
            } else {
                let (line, column) = self.peek()
                    .map(|token| (token.line, token.column))
                    .unwrap_or((1, 1));
                let return_type = self.parse_type()?;
                let name = self.expect_identifier()?;
                self.expect_symbol("(")?;
                let parameters = self.parse_parameters_after_open()?;
                let body = self.parse_block()?;
                items.push(Item::Function(Function { name, return_type, parameters, body, line, column, is_static: false }));
            }
        }
        Ok(Program { items })
    }

    fn parse_type_declaration(&mut self, kind: &str) -> Result<Item, ParseError> {
        let name = self.expect_identifier()?;
        let base = if (kind == "class" || kind == "interface") && self.take_symbol(":") {
            Some(self.expect_identifier()?)
        } else { None };
        let mut interfaces = Vec::new();
        if (kind == "class" || kind == "struct") && self.take_keyword("implements") {
            loop {
                interfaces.push(self.expect_identifier()?);
                if !self.take_symbol(",") { break; }
            }
        }
        self.expect_symbol("{")?;
        let mut members = Vec::new();
        while !self.check_symbol("}") && !self.at_end() {
            let (is_static, restricted_visibility) = self.skip_modifiers();
            if restricted_visibility {
                return Err(self.error("دسترسی private و protected تا زمان پیاده‌سازی کنترل دسترسی پشتیبانی نمی‌شود"));
            }
            if self.peek().is_some_and(|t| t.kind == TokenKind::Identifier && t.lexeme == name)
                && self.peek_n(1).is_some_and(|t| t.kind == TokenKind::Symbol && t.lexeme == "(") {
                if kind == "interface" {
                    return Err(self.error("پیمان نمی‌تواند سازنده تعریف کند"));
                }
                if is_static { return Err(self.error("سازنده نمی‌تواند ایستا باشد")); }
                self.advance();
                self.advance();
                let parameters = self.parse_parameters_after_open()?;
                let body = self.parse_block()?;
                members.push(Member::Constructor { parameters, body });
                continue;
            }
            let (line, column) = self.peek()
                .map(|token| (token.line, token.column))
                .unwrap_or((1, 1));
            let ty = self.parse_type()?;
            let member_name = self.expect_identifier()?;
            if self.take_symbol("(") {
                let parameters = self.parse_parameters_after_open()?;
                if kind == "interface" && is_static {
                    return Err(self.error("روش ایستا در پیمان پشتیبانی نمی‌شود"));
                }
                let has_body = !self.take_symbol(";");
                if kind == "interface" && has_body {
                    return Err(self.error("پیمان تنها امضای روش را می‌پذیرد؛ بدنهٔ روش در رابط پشتیبانی نمی‌شود"));
                }
                let body = if has_body { self.parse_block()? } else { Vec::new() };
                members.push(Member::Method(Function { name: member_name, return_type: ty, parameters, body, line, column, is_static }));
            } else if self.take_symbol("{") {
                if is_static { return Err(self.error("ویژگی ایستا هنوز در مدل اجرایی پشتیبانی نمی‌شود")); }
                let mut has_get = false;
                let mut has_set = false;
                while !self.check_symbol("}") && !self.at_end() {
                    let (_, restricted_visibility) = self.skip_modifiers();
                    if restricted_visibility {
                        return Err(self.error("دسترسی private و protected برای ویژگی‌داده‌ها پشتیبانی نمی‌شود"));
                    }
                    let accessor = self.expect_identifier()?;
                    match accessor.as_str() {
                        "get" | "دریافت" => has_get = true,
                        "set" | "گماردن" => has_set = true,
                        _ => return Err(self.error("در ویژگی تنها دریافت یا گماردن پذیرفته می‌شود")),
                    }
                    if self.take_symbol("{") {
                        if kind == "interface" {
                            return Err(self.error("ویژگی پیمان تنها امضای دریافت و گماردن را می‌پذیرد؛ بدنهٔ دسترسی‌گر پشتیبانی نمی‌شود"));
                        }
                        let mut depth = 1usize;
                        while depth > 0 && !self.at_end() {
                            if self.take_symbol("{") { depth += 1; }
                            else if self.take_symbol("}") { depth -= 1; }
                            else { self.advance(); }
                        }
                    } else {
                        self.expect_symbol(";")?;
                    }
                }
                self.expect_symbol("}")?;
                if !has_get && !has_set { return Err(self.error("ویژگی باید دست‌کم یک دریافت یا گماردن داشته باشد")); }
                members.push(Member::Property { name: member_name, ty, has_get, has_set });
            } else {
                if kind == "interface" { return Err(self.error("پیمان تنها امضای روش را می‌پذیرد و فیلد در رابط پشتیبانی نمی‌شود")); }
                if is_static { return Err(self.error("فیلد ایستا هنوز در مدل اجرایی پشتیبانی نمی‌شود")); }
                let initializer = if self.take_symbol("=") { Some(self.parse_expression(0)?) } else { None };
                self.expect_symbol(";")?;
                members.push(Member::Field { name: member_name, ty, initializer });
            }
        }
        self.expect_symbol("}")?;
        match kind {
            "class" => Ok(Item::Class { name, base, interfaces, members }),
            "struct" => Ok(Item::Struct { name, interfaces, members }),
            "interface" => Ok(Item::Interface { name, base, members }),
            _ => Err(self.error("گونهٔ تعریف ناشناخته است")),
        }
    }

    fn parse_parameters_after_open(&mut self) -> Result<Vec<Parameter>, ParseError> {
        let mut parameters = Vec::new();
        if self.take_symbol(")") { return Ok(parameters); }
        loop {
            let ty = self.parse_type()?;
            let name = self.expect_identifier()?;
            parameters.push(Parameter { name, ty });
            if self.take_symbol(")") { break; }
            self.expect_symbol(",")?;
        }
        Ok(parameters)
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, ParseError> {
        self.expect_symbol("{")?;
        let mut statements = Vec::new();
        while !self.check_symbol("}") && !self.at_end() {
            statements.push(self.parse_statement()?);
        }
        self.expect_symbol("}")?;
        Ok(statements)
    }

    fn looks_like_variable_declaration(&self) -> bool {
        let Some(first) = self.peek() else { return false; };
        if !(first.kind == TokenKind::Identifier ||
            matches!(first.kind, TokenKind::Keyword("void" | "int" | "float" | "double" | "string" | "char" | "bool" | "var"))) {
            return false;
        }
        let mut offset = 1;
        while self.peek_n(offset).is_some_and(|token| token.kind == TokenKind::Symbol && token.lexeme == "[")
            && self.peek_n(offset + 1).is_some_and(|token| token.kind == TokenKind::Symbol && token.lexeme == "]") {
            offset += 2;
        }
        self.peek_n(offset).is_some_and(|token| token.kind == TokenKind::Identifier)
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = self.peek().map(|token| (token.line, token.column)).unwrap_or((1, 1));
        let statement = self.parse_statement_inner()?;
        Ok(Statement::Located { statement: Box::new(statement), line, column })
    }

    fn parse_statement_inner(&mut self) -> Result<Statement, ParseError> {
        if self.looks_like_variable_declaration() {
            let ty = self.parse_type()?;
            let name = self.expect_identifier()?;
            let initializer = if self.take_symbol("=") { Some(self.parse_expression(0)?) } else { None };
            self.expect_symbol(";")?;
            return Ok(Statement::Variable { name, ty, initializer });
        }
        if self.check_symbol("{") { return Ok(Statement::Block(self.parse_block()?)); }
        if self.take_keyword("return") {
            let value = if self.check_symbol(";") { None } else { Some(self.parse_expression(0)?) };
            self.expect_symbol(";")?;
            return Ok(Statement::Return(value));
        }
        if self.take_keyword("if") {
            self.expect_symbol("(")?;
            let condition = self.parse_expression(0)?;
            self.expect_symbol(")")?;
            let then_branch = Box::new(self.parse_statement()?);
            let else_branch = if self.take_keyword("else") { Some(Box::new(self.parse_statement()?)) } else { None };
            return Ok(Statement::If { condition, then_branch, else_branch });
        }
        if self.take_keyword("do") {
            let body = Box::new(self.parse_statement()?);
            if !self.take_keyword("while") {
                return Err(self.error("پس از بدنهٔ حلقهٔ انجام، شرط while لازم است"));
            }
            self.expect_symbol("(")?;
            let condition = self.parse_expression(0)?;
            self.expect_symbol(")")?;
            self.expect_symbol(";")?;
            return Ok(Statement::DoWhile { body, condition });
        }
        if self.take_keyword("while") {
            self.expect_symbol("(")?;
            let condition = self.parse_expression(0)?;
            self.expect_symbol(")")?;
            let body = Box::new(self.parse_statement()?);
            return Ok(Statement::While { condition, body });
        }
        if self.take_keyword("for") {
            self.expect_symbol("(")?;
            let initializer = if self.take_symbol(";") {
                None
            } else {
                let statement = self.parse_for_initializer()?;
                Some(Box::new(statement))
            };
            let condition = if self.check_symbol(";") { None } else { Some(self.parse_expression(0)?) };
            self.expect_symbol(";")?;
            let increment = if self.check_symbol(")") { None } else { Some(self.parse_expression(0)?) };
            self.expect_symbol(")")?;
            let body = Box::new(self.parse_statement()?);
            return Ok(Statement::For { initializer, condition, increment, body });
        }
        if self.take_keyword("break") {
            self.expect_symbol(";")?;
            return Ok(Statement::Break);
        }
        if self.take_keyword("continue") {
            self.expect_symbol(";")?;
            return Ok(Statement::Continue);
        }
        let expression = self.parse_expression(0)?;
        self.expect_symbol(";")?;
        Ok(Statement::Expression(expression))
    }

    fn parse_for_initializer(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = self.peek().map(|token| (token.line, token.column)).unwrap_or((1, 1));
        let statement = self.parse_for_initializer_inner()?;
        Ok(Statement::Located { statement: Box::new(statement), line, column })
    }

    fn parse_for_initializer_inner(&mut self) -> Result<Statement, ParseError> {
        if self.looks_like_variable_declaration() {
            let ty = self.parse_type()?;
            let name = self.expect_identifier()?;
            let initializer = if self.take_symbol("=") { Some(self.parse_expression(0)?) } else { None };
            self.expect_symbol(";")?;
            Ok(Statement::Variable { name, ty, initializer })
        } else {
            let expression = self.parse_expression(0)?;
            self.expect_symbol(";")?;
            Ok(Statement::Expression(expression))
        }
    }

    fn precedence(operator: &str) -> u8 {
        match operator {
            "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>=" => 1,
            "||" => 2, "&&" => 3, "|" => 4, "^" => 5, "&" => 6,
            "==" | "!=" => 7, "<" | ">" | "<=" | ">=" => 8,
            "<<" | ">>" => 9, "+" | "-" => 10, "*" | "/" | "%" => 11,
            _ => 0,
        }
    }

    fn parse_expression(&mut self, minimum: u8) -> Result<Expr, ParseError> {
        let (line, column) = self.peek().map(|token| (token.line, token.column)).unwrap_or((1, 1));
        let expression = self.parse_expression_inner(minimum)?;
        Ok(Expr::Located { expression: Box::new(expression), line, column })
    }

    fn parse_expression_inner(&mut self, minimum: u8) -> Result<Expr, ParseError> {
        let mut left = self.parse_prefix()?;
        loop {
            if self.take_symbol("[") {
                let index = self.parse_expression(0)?;
                self.expect_symbol("]")?;
                left = Expr::Index { target: Box::new(left), index: Box::new(index) };
                continue;
            }
            if self.take_symbol(".") {
                let name = self.expect_identifier()?;
                left = Expr::Member { object: Box::new(left), name };
                continue;
            }
            if self.take_symbol("++") || self.take_symbol("--") {
                let operator = format!("post{}", self.previous().lexeme);
                left = Expr::Unary { operator, operand: Box::new(left) };
                continue;
            }
            if self.take_symbol("(") {
                let mut arguments = Vec::new();
                if !self.take_symbol(")") {
                    loop {
                        arguments.push(self.parse_expression(0)?);
                        if self.take_symbol(")") { break; }
                        self.expect_symbol(",")?;
                    }
                }
                left = Expr::Call { callee: Box::new(left), arguments };
                continue;
            }
            let operator = match self.peek() {
                Some(t) if t.kind == TokenKind::Symbol => t.lexeme.clone(),
                _ => break,
            };
            let precedence = Self::precedence(&operator);
            if precedence < minimum || precedence == 0 { break; }
            let (operator_line, operator_column) = self.peek()
                .map(|token| (token.line, token.column))
                .unwrap_or((1, 1));
            self.advance();
            let next_minimum = if precedence == 1 { precedence } else { precedence + 1 };
            let right = self.parse_expression(next_minimum)?;
            left = Expr::Located {
                expression: Box::new(Expr::Binary {
                    left: Box::new(left),
                    operator,
                    right: Box::new(right),
                }),
                line: operator_line,
                column: operator_column,
            };
        }
        if minimum <= 1 && self.take_symbol("?") {
            let when_true = self.parse_expression(0)?;
            self.expect_symbol(":")?;
            let when_false = self.parse_expression(1)?;
            left = Expr::Conditional {
                condition: Box::new(left),
                when_true: Box::new(when_true),
                when_false: Box::new(when_false),
            };
        }
        Ok(left)
    }

    fn parse_interpolated_string(token: &Token) -> Result<Expr, ParseError> {
        let chars: Vec<char> = token.lexeme.chars().collect();
        if chars.len() < 3 || chars[0] as u32 != 36 || chars[1] as u32 != 34 || chars.last().map(|c| *c as u32) != Some(34) {
            return Err(ParseError { message: "رشتهٔ درون‌یابی‌شده قالب معتبری ندارد".into(), line: token.line, column: token.column });
        }
        let body = &chars[2..chars.len() - 1];
        let mut parts = Vec::<Expr>::new();
        let mut literal_start = 0usize;
        let mut index = 0usize;
        while index < body.len() {
            if body[index] as u32 == 92 {
                index = (index + 2).min(body.len());
                continue;
            }
            if body[index] as u32 == 123 && body.get(index + 1).is_some_and(|next| *next as u32 == 123) {
                index += 2;
                continue;
            }
            if body[index] as u32 == 125 {
                if body.get(index + 1).is_some_and(|next| *next as u32 == 125) {
                    index += 2;
                    continue;
                }
                return Err(ParseError { message: "آکولاد بسته در رشتهٔ درون‌یابی‌شده باید به صورت «}}» نوشته شود".into(), line: token.line, column: token.column });
            }
            if body[index] as u32 != 123 {
                index += 1;
                continue;
            }
            if index > literal_start {
                let text: String = body[literal_start..index].iter().collect();
                let text = text.replace("{{", "{").replace("}}", "}");
                parts.push(Expr::String(String::from("\"") + &text + "\""));
            }
            let expression_start = index + 1;
            let mut cursor = expression_start;
            let mut depth = 1usize;
            let mut quote: Option<char> = None;
            let mut escaped = false;
            while cursor < body.len() && depth > 0 {
                let current = body[cursor];
                if let Some(active_quote) = quote {
                    if escaped { escaped = false; }
                    else if current as u32 == 92 { escaped = true; }
                    else if current == active_quote { quote = None; }
                } else {
                    match current as u32 {
                        34 | 39 => quote = Some(current),
                        123 => depth += 1,
                        125 => depth -= 1,
                        _ => {}
                    }
                }
                cursor += 1;
            }
            if depth != 0 {
                return Err(ParseError { message: "عبارت درون‌یابی‌شده با «}» بسته نشده است".into(), line: token.line, column: token.column });
            }
            let expression_text: String = body[expression_start..cursor - 1].iter().collect();
            if expression_text.trim().is_empty() {
                return Err(ParseError { message: "عبارت درون‌یابی‌شده نمی‌تواند تهی باشد".into(), line: token.line, column: token.column });
            }
            let tokens = crate::lexer::lex(&expression_text).map_err(|error| ParseError {
                message: error.message, line: token.line, column: token.column,
            })?;
            let mut parser = Parser::new(tokens);
            let expression = parser.parse_expression(0)?;
            if !parser.at_end() {
                return Err(ParseError { message: "عبارت درون‌یابی‌شده دارای نشانه‌های اضافی است".into(), line: token.line, column: token.column });
            }
            parts.push(expression);
            index = cursor;
            literal_start = cursor;
        }
        if literal_start < body.len() || parts.is_empty() {
            let text: String = body[literal_start..].iter().collect();
            let text = text.replace("{{", "{").replace("}}", "}");
            parts.push(Expr::String(String::from("\"") + &text + "\""));
        }
        let mut expression = parts.remove(0);
        for part in parts {
            expression = Expr::Binary { left: Box::new(expression), operator: "+".into(), right: Box::new(part) };
        }
        Ok(expression)
    }

    fn parse_prefix(&mut self) -> Result<Expr, ParseError> {
        if self.take_keyword("this") { return Ok(Expr::This); }
        if self.take_keyword("new") {
            let ty = self.parse_type()?;
            self.expect_symbol("(")?;
            let mut arguments = Vec::new();
            if !self.take_symbol(")") {
                loop {
                    arguments.push(self.parse_expression(0)?);
                    if self.take_symbol(")") { break; }
                    self.expect_symbol(",")?;
                }
            }
            return Ok(Expr::New { ty, arguments });
        }
        if self.take_symbol("~") {
            let operand = self.parse_expression(12)?;
            return Ok(Expr::Unary { operator: "~".into(), operand: Box::new(operand) });
        }
        if self.take_symbol("++") || self.take_symbol("--") {
            let operator = self.previous().lexeme.clone();
            let operand = self.parse_expression(12)?;
            return Ok(Expr::Unary { operator, operand: Box::new(operand) });
        }
        if self.take_symbol("!") || self.take_symbol("-") || self.take_symbol("+") {
            let operator = self.previous().lexeme.clone();
            let operand = self.parse_expression(12)?;
            return Ok(Expr::Unary { operator, operand: Box::new(operand) });
        }
        if self.take_symbol("(") {
            let expression = self.parse_expression(0)?;
            self.expect_symbol(")")?;
            return Ok(Expr::Group(Box::new(expression)));
        }
        if self.take_symbol("[") {
            let mut values = Vec::new();
            if !self.take_symbol("]") {
                loop {
                    values.push(self.parse_expression(0)?);
                    if self.take_symbol("]") { break; }
                    self.expect_symbol(",")?;
                }
            }
            return Ok(Expr::Array(values));
        }
        let token = self.advance().ok_or_else(|| self.error("عبارت ناتمام است"))?;
        Ok(match token.kind {
            TokenKind::Identifier => Expr::Name(token.lexeme),
            TokenKind::Number => Expr::Number(token.lexeme),
            TokenKind::StringLiteral if token.lexeme.starts_with("$") =>
                return Self::parse_interpolated_string(&token),
            TokenKind::StringLiteral => Expr::String(token.lexeme),
            TokenKind::CharacterLiteral => Expr::Character(token.lexeme),
            TokenKind::Keyword("true") => Expr::Boolean(true),
            TokenKind::Keyword("false") => Expr::Boolean(false),
            TokenKind::Keyword("null") => Expr::Null,
            _ => return Err(ParseError { message: "این نشانه نمی‌تواند آغازگر عبارت باشد".into(), line: token.line, column: token.column }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Expr, Item, Member, Parser, Statement};
    use crate::lexer::lex;

    #[test]
    fn rejects_interface_constructors() {
        let source = "پیمان حرکت { حرکت()؛ }";
        let tokens = lex(source).unwrap();
        assert!(Parser::new(tokens).parse_program().is_err());
    }

    #[test]
    fn rejects_static_interface_methods() {
        let source = "پیمان حرکت { ایستا تهی جابه‌جا()؛ }";
        assert!(Parser::new(lex(source).unwrap()).parse_program().is_err());
    }

    #[test]
    fn parses_persian_class_and_method() {
        let source = "همگانی رده بازیکن { همگانی عدد جان = ۱۰۰; تهی آغاز() { اگر (جان > ۰) { چاپ(\"آماده\"); } } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert_eq!(program.items.len(), 1);
        match &program.items[0] {
            Item::Class { name, members, .. } => {
                assert_eq!(name, "بازیکن");
                assert_eq!(members.len(), 2);
                assert!(matches!(members[0], Member::Field { .. }));
                assert!(matches!(members[1], Member::Method(_)));
            }
            _ => panic!("expected class"),
        }
    }

    #[test]
    fn accepts_natural_persian_import_phrase() {
        let source = "استفاده از رافوک.پایه; همگانی رده برنامه {}";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert_eq!(program.items[0], Item::Import("رافوک.پایه".into()));
    }

    #[test]
    fn parses_native_persian_punctuation() {
        let source = "استفاده از رافوک.پایه؛ همگانی رده برنامه { تهی آغاز() { چاپ(۱، ۲)؛ } }";
        assert!(Parser::new(lex(source).unwrap()).parse_program().is_ok());
    }

    #[test]
    fn parses_top_level_functions_in_both_languages() {
        let english = "public int Add(int left, int right) { return left + right; }";
        let persian = "همگانی عدد جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ }";
        assert!(Parser::new(lex(english).unwrap()).parse_program().is_ok());
        assert!(Parser::new(lex(persian).unwrap()).parse_program().is_ok());
    }

    #[test]
    fn parses_structs_and_interface_signatures() {
        let source = "ساختار جایگاه { عدد ایکس; } پیمان حرکت { تهی جابه‌جا(عدد مقدار); }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(program.items[0], Item::Struct { .. }));
        assert!(matches!(program.items[1], Item::Interface { .. }));
    }
    #[test]
    fn parses_multiple_interfaces_on_structs() {
        let source = "struct Point implements IReadable, IWritable {}";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[0], Item::Struct { interfaces, .. }
            if interfaces == &vec!["IReadable".to_string(), "IWritable".to_string()]));
    }

    #[test]
    fn parses_multiple_interfaces_with_optional_class_base() {
        let source = "class Player : Entity implements IMovable, IAttackable {}";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[0], Item::Class { base: Some(base), interfaces, .. }
            if base == "Entity" && interfaces == &vec!["IMovable".to_string(), "IAttackable".to_string()]));
        let persian = "رده بازیکن پیاده‌سازی حرکت، حمله {}";
        let program = Parser::new(lex(persian).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[0], Item::Class { base: None, interfaces, .. }
            if interfaces == &vec!["حرکت".to_string(), "حمله".to_string()]));
    }

    #[test]
    fn preserves_interface_inheritance_in_the_syntax_tree() {
        let source = "پیمان پایه { تهی اجرا()؛ } پیمان پیشرفته : پایه { تهی توقف()؛ }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[1], Item::Interface { base: Some(base), .. } if base == "پایه"));
    }

    #[test]
    fn rejects_interface_method_bodies_until_default_interface_methods_exist() {
        let source = "پیمان حرکت { تهی جابه‌جا() {} }";
        assert!(Parser::new(lex(source).unwrap()).parse_program().is_err());
    }
    #[test]
    fn parses_interface_property_contracts() {
        let source = "interface IValue { int Value { get; set; } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[0], Item::Interface { members, .. }
            if matches!(&members[0], Member::Property { name, ty, has_get: true, has_set: true } if name == "Value" && ty == "int")));
    }

    #[test]
    fn rejects_interface_property_accessor_bodies() {
        let source = "interface IValue { int Value { get { return 1; } } }";
        assert!(Parser::new(lex(source).unwrap()).parse_program().is_err());
    }

    #[test]
    fn rejects_interface_fields_and_properties() {
        for source in [
            "پیمان حرکت { عدد سرعت؛ }",
        ] {
            assert!(Parser::new(lex(source).unwrap()).parse_program().is_err());
        }
    }
    #[test]
    fn rejects_visibility_modifiers_that_are_not_enforced_yet() {
        for source in [
            "رده برنامه { private عدد جان؛ }",
            "رده برنامه { protected تهی اجرا() {} }",
            "private تهی اجرا() {}",
        ] {
            assert!(Parser::new(lex(source).unwrap()).parse_program().is_err(), "accepted unsupported visibility: {source}");
        }
    }
    #[test]
    fn rejects_malformed_interpolated_string_braces() {
        for source in [r#"تهی آغاز() { چاپ($"unmatched }")؛ }"#, r#"تهی آغاز() { چاپ($"{}")؛ }"#] {
            assert!(Parser::new(lex(source).unwrap()).parse_program().is_err());
        }
    }

    #[test]
    fn parses_array_literals_and_index_access() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار = [۱, ۲, ۳][۰]; } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[0], Item::Class { members, .. } if matches!(&members[0], Member::Method(function) if matches!(&function.body[0], Statement::Located { statement, .. } if matches!(statement.as_ref(), Statement::Variable { .. })))));
    }

    #[test]
    fn parses_array_type_declarations() {
        let source = "رده بازیکن {} رده برنامه { بازیکن[] هدف؛ تهی آغاز() { بازیکن[] گروه = [نو بازیکن()]؛ } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[1], Item::Class { members, .. } if matches!(&members[0], Member::Field { ty, .. } if ty == "بازیکن[]")));
    }

    #[test]
    fn parses_object_creation_and_current_instance() {
        let source = "رده بازیکن { بازیکن سازنده() { این.جان = ۱; } تهی آغاز() { بازیکن دیگر = نو بازیکن(); } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        match &program.items[0] {
            Item::Class { members, .. } => {
                assert!(matches!(members[0], Member::Method(_)));
                assert!(matches!(members[1], Member::Method(_)));
            }
            _ => panic!("expected class"),
        }
    }

    #[test]
    fn parses_conditional_expressions_and_nested_false_branches() {
        for source in [
            "void main() { int x = ready ? 10 : 20; }",
            "تهی آغاز() { عدد x = درست؟ ۱۰ : نادرست؟ ۲۰ : ۳۰؛ }",
        ] {
            let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
            assert!(matches!(&program.items[0], Item::Function(function)
                if matches!(&function.body[0], Statement::Located { statement, .. }
                    if matches!(statement.as_ref(), Statement::Variable { initializer: Some(Expr::Located { expression, .. }), .. }
                        if matches!(expression.as_ref(), Expr::Conditional { .. })))));
        }
    }

    #[test]
    fn parses_english_and_persian_do_while_loops() {
        for source in [
            "void main() { do { print(1); } while (false); }",
            "تهی آغاز() { انجام { چاپ(۱)؛ } تاوقتی (نادرست)؛ }",
        ] {
            let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
            assert!(matches!(&program.items[0], Item::Function(function)
                if matches!(&function.body[0], Statement::Located { statement, .. }
                    if matches!(statement.as_ref(), Statement::DoWhile { .. }))));
        }
    }

    #[test]
    fn parses_persian_for_loop_and_loop_controls() {
        let source = "رده برنامه { تهی آغاز() { برای (عدد شمار = ۰; شمار < ۳; شمار += ۱) { اگر (شمار == ۲) { بشکن; } ادامه; } } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        match &program.items[0] {
            Item::Class { members, .. } => match &members[0] {
                Member::Method(function) => assert!(matches!(&function.body[0], Statement::Located { statement, .. } if matches!(statement.as_ref(), Statement::For { .. }))),
                _ => panic!("expected method"),
            },
            _ => panic!("expected class"),
        }
    }

    #[test]
    fn parses_auto_property_and_constructor() {
        let source = "رده بازیکن { عدد جان { get; set; } بازیکن(عدد آغازین) { جان = آغازین; } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        match &program.items[0] {
            Item::Class { members, .. } => {
                assert!(matches!(members[0], Member::Property { has_get: true, has_set: true, .. }));
                assert!(matches!(members[1], Member::Constructor { .. }));
            }
            _ => panic!("expected class"),
        }
    }

    #[test]
    fn parses_english_class_with_inheritance() {
        let source = "public class Player : Entity { void Start() { return; } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(matches!(&program.items[0], Item::Class { base: Some(base), .. } if base == "Entity"));
    }
    #[test]
    fn parses_bitwise_precedence_and_compound_assignments() {
        let source = "تهی آغاز() { عدد مقدار = ~۱ & ۳ | ۴ ^ ۲ << ۱؛ مقدار &= ۷؛ مقدار |= ۲؛ مقدار ^= ۱؛ مقدار <<= ۱؛ مقدار >>= ۲؛ }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert_eq!(program.items.len(), 1);
    }

}
