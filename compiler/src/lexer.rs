#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Identifier,
    Keyword(&'static str),
    Number,
    StringLiteral,
    CharacterLiteral,
    Symbol,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

fn keyword(word: &str) -> Option<&'static str> {
    Some(match word {
        "using" | "استفاده" => "using",
        "public" | "همگانی" => "public",
        "private" | "نهان" => "private",
        "protected" | "وابسته" => "protected",
        "class" | "رده" => "class",
        "struct" | "ساختار" => "struct",
        "interface" | "پیمان" => "interface",
        "void" | "تهی" => "void",
        "int" | "عدد" => "int",
        "float" | "اعشاری" => "float",
        "double" | "دوریز" => "double",
        "string" | "رشته" => "string",
        "bool" | "درست‌نما" => "bool",
        "if" | "اگر" => "if",
        "else" | "وگرنه" => "else",
        "while" | "تاوقتی" => "while",
        "for" | "برای" => "for",
        "return" | "بازگردان" => "return",
        "new" | "نو" => "new",
        "this" | "این" => "this",
        "static" | "ایستا" => "static",
        "true" | "درست" => "true",
        "false" | "نادرست" => "false",
        "null" | "تهی‌ارجاع" => "null",
        "break" | "بشکن" => "break",
        "continue" | "ادامه" => "continue",
        _ => return None,
    })
}

fn ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric() || c == '\u{200c}'
}

fn digit_value(c: char) -> Option<char> {
    match c {
        '۰'..='۹' => char::from_u32('0' as u32 + (c as u32 - '۰' as u32)),
        '٠'..='٩' => char::from_u32('0' as u32 + (c as u32 - '٠' as u32)),
        _ if c.is_ascii_digit() => Some(c),
        _ => None,
    }
}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let (mut i, mut line, mut column) = (0usize, 1usize, 1usize);

    let advance = |c: char, line: &mut usize, column: &mut usize| {
        if c == '\n' { *line += 1; *column = 1; } else { *column += 1; }
    };

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            advance(c, &mut line, &mut column);
            i += 1;
            continue;
        }
        let start = i;
        let start_line = line;
        let start_column = column;

        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            advance(chars[i], &mut line, &mut column);
            advance(chars[i + 1], &mut line, &mut column);
            i += 2;
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '/' {
                    advance(chars[i], &mut line, &mut column);
                    advance(chars[i + 1], &mut line, &mut column);
                    i += 2;
                    closed = true;
                    break;
                }
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            if !closed {
                return Err(LexError { message: "پایان دیدگاه چندخطی پیدا نشد".into(), line: start_line, column: start_column });
            }
            continue;
        }

        let kind;
        if c == '"' || c == '\'' || (c == '$' && i + 1 < chars.len() && chars[i + 1] == '"') {
            let prefixed = c == '$';
            if prefixed {
                advance(c, &mut line, &mut column);
                i += 1;
            }
            let quote = if prefixed { '"' } else { c };
            i += 1;
            advance(quote, &mut line, &mut column);
            let mut closed = false;
            while i < chars.len() {
                let x = chars[i];
                if x == '\n' && quote == '\'' {
                    return Err(LexError { message: "نویسهٔ متنی نباید از خط بگذرد".into(), line: start_line, column: start_column });
                }
                advance(x, &mut line, &mut column);
                i += 1;
                if x == '\\' && i < chars.len() {
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                } else if x == quote {
                    closed = true;
                    break;
                }
            }
            if !closed {
                return Err(LexError { message: "رشته یا نویسه بسته نشده است".into(), line: start_line, column: start_column });
            }
            kind = if quote == '"' { TokenKind::StringLiteral } else { TokenKind::CharacterLiteral };
        } else if digit_value(c).is_some() {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() {
                if digit_value(chars[i]).is_some() {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '.' || chars[i] == '٫' {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '_' {
                    i += 1;
                    advance('_', &mut line, &mut column);
                } else if (chars[i] == 'e' || chars[i] == 'E') && i + 1 < chars.len() {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                        advance(chars[i], &mut line, &mut column);
                        i += 1;
                    }
                    while i < chars.len() && digit_value(chars[i]).is_some() {
                        advance(chars[i], &mut line, &mut column);
                        i += 1;
                    }
                } else { break; }
            }
            while i < chars.len() && matches!(chars[i], 'f' | 'F' | 'd' | 'D' | 'u' | 'U' | 'l' | 'L') {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            kind = TokenKind::Number;
        } else if ident_start(c) {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() && ident_continue(chars[i]) {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            kind = keyword(&word).map(TokenKind::Keyword).unwrap_or(TokenKind::Identifier);
        } else {
            const OPERATORS: &[&str] = &[
                ">>>=", "<<=", ">>=", "==", "!=", "<=", ">=", "&&", "||", "++", "--",
                "+=", "-=", "*=", "/=", "%=", "=>", "->", "::", "<<", ">>", "??", "?.",
                "&=", "|=", "^=", "**",
            ];
            let remaining: String = chars[i..].iter().take(4).collect();
            let matched = OPERATORS.iter().find(|op| remaining.starts_with(**op));
            let count = matched.map(|op| op.chars().count()).unwrap_or(1);
            for _ in 0..count {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let symbol: String = chars[start..i].iter().collect();
            if !symbol.chars().all(|x| "(){}[];,.?:+-*/%!=<>|&^~".contains(x)) {
                return Err(LexError { message: format!("نشان ناشناخته: {symbol}"), line: start_line, column: start_column });
            }
            kind = TokenKind::Symbol;
        }

        let lexeme: String = chars[start..i].iter().collect();
        tokens.push(Token { kind, lexeme, line: start_line, column: start_column });
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{lex, TokenKind};

    #[test]
    fn recognizes_english_and_persian_keywords_as_same_tokens() {
        let english = lex("public class Player { void Start() {} }").unwrap();
        let persian = lex("همگانی رده بازیکن { تهی آغاز() {} }").unwrap();
        assert_eq!(english[0].kind, persian[0].kind);
        assert_eq!(english[1].kind, persian[1].kind);
        assert_eq!(english[4].kind, persian[4].kind);
    }

    #[test]
    fn keeps_persian_identifiers_and_tracks_positions() {
        let tokens = lex("رده بازیکن\n{ عدد جان = ۱۲; }").unwrap();
        assert_eq!(tokens[1].lexeme, "بازیکن");
        assert_eq!(tokens[2].line, 2);
    }

    #[test]
    fn recognizes_float_suffix_and_interpolated_strings() {
        let tokens = lex(r#"عدد سرعت = 5f; رشته نام = $"درود {بازیکن}";"#).unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 1);
        assert!(tokens.iter().any(|t| t.kind == TokenKind::StringLiteral && t.lexeme.starts_with("$")));
    }

    #[test]
    fn supports_persian_and_arabic_indic_digits() {
        let tokens = lex("۱۲۳ ١٢٣ 123").unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 3);
    }

    #[test]
    fn skips_comments_and_reports_unclosed_strings() {
        assert_eq!(lex("// comment\nعدد x;").unwrap().len(), 3);
        assert!(lex("چاپ(\"ناتمام)").is_err());
    }
}
 && i + 1 < chars.len() && chars[i + 1] == '"') {
            let prefixed = c == '
            let mut closed = false;
            while i < chars.len() {
                let x = chars[i];
                if x == '\n' && quote == '\'' {
                    return Err(LexError { message: "نویسهٔ متنی نباید از خط بگذرد".into(), line: start_line, column: start_column });
                }
                advance(x, &mut line, &mut column);
                i += 1;
                if x == '\\' && i < chars.len() {
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                } else if x == quote {
                    closed = true;
                    break;
                }
            }
            if !closed {
                return Err(LexError { message: "رشته یا نویسه بسته نشده است".into(), line: start_line, column: start_column });
            }
            kind = if quote == '"' { TokenKind::StringLiteral } else { TokenKind::CharacterLiteral };
        } else if digit_value(c).is_some() {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() {
                if digit_value(chars[i]).is_some() {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '.' || chars[i] == '٫' {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '_' {
                    i += 1;
                    advance('_', &mut line, &mut column);
                } else { break; }
            }
            kind = TokenKind::Number;
        } else if ident_start(c) {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() && ident_continue(chars[i]) {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            kind = keyword(&word).map(TokenKind::Keyword).unwrap_or(TokenKind::Identifier);
        } else {
            const OPERATORS: &[&str] = &[
                ">>>=", "<<=", ">>=", "==", "!=", "<=", ">=", "&&", "||", "++", "--",
                "+=", "-=", "*=", "/=", "%=", "=>", "->", "::", "<<", ">>", "??", "?.",
                "&=", "|=", "^=", "**",
            ];
            let remaining: String = chars[i..].iter().take(4).collect();
            let matched = OPERATORS.iter().find(|op| remaining.starts_with(**op));
            let count = matched.map(|op| op.chars().count()).unwrap_or(1);
            for _ in 0..count {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let symbol: String = chars[start..i].iter().collect();
            if !symbol.chars().all(|x| "(){}[];,.?:+-*/%!=<>|&^~".contains(x)) {
                return Err(LexError { message: format!("نشان ناشناخته: {symbol}"), line: start_line, column: start_column });
            }
            kind = TokenKind::Symbol;
        }

        let lexeme: String = chars[start..i].iter().collect();
        tokens.push(Token { kind, lexeme, line: start_line, column: start_column });
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{lex, TokenKind};

    #[test]
    fn recognizes_english_and_persian_keywords_as_same_tokens() {
        let english = lex("public class Player { void Start() {} }").unwrap();
        let persian = lex("همگانی رده بازیکن { تهی آغاز() {} }").unwrap();
        assert_eq!(english[0].kind, persian[0].kind);
        assert_eq!(english[1].kind, persian[1].kind);
        assert_eq!(english[4].kind, persian[4].kind);
    }

    #[test]
    fn keeps_persian_identifiers_and_tracks_positions() {
        let tokens = lex("رده بازیکن\n{ عدد جان = ۱۲; }").unwrap();
        assert_eq!(tokens[1].lexeme, "بازیکن");
        assert_eq!(tokens[2].line, 2);
    }

    #[test]
    fn supports_persian_and_arabic_indic_digits() {
        let tokens = lex("۱۲۳ ١٢٣ 123").unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 3);
    }

    #[test]
    fn skips_comments_and_reports_unclosed_strings() {
        assert_eq!(lex("// comment\nعدد x;").unwrap().len(), 3);
        assert!(lex("چاپ(\"ناتمام)").is_err());
    }
}
;
            if prefixed {
                advance(c, &mut line, &mut column);
                i += 1;
            }
            let quote = if prefixed { '"' } else { c };
            i += 1;
            advance(quote, &mut line, &mut column);
            let mut closed = false;
            while i < chars.len() {
                let x = chars[i];
                if x == '\n' && quote == '\'' {
                    return Err(LexError { message: "نویسهٔ متنی نباید از خط بگذرد".into(), line: start_line, column: start_column });
                }
                advance(x, &mut line, &mut column);
                i += 1;
                if x == '\\' && i < chars.len() {
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                } else if x == quote {
                    closed = true;
                    break;
                }
            }
            if !closed {
                return Err(LexError { message: "رشته یا نویسه بسته نشده است".into(), line: start_line, column: start_column });
            }
            kind = if quote == '"' { TokenKind::StringLiteral } else { TokenKind::CharacterLiteral };
        } else if digit_value(c).is_some() {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() {
                if digit_value(chars[i]).is_some() {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '.' || chars[i] == '٫' {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '_' {
                    i += 1;
                    advance('_', &mut line, &mut column);
                } else { break; }
            }
            kind = TokenKind::Number;
        } else if ident_start(c) {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() && ident_continue(chars[i]) {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            kind = keyword(&word).map(TokenKind::Keyword).unwrap_or(TokenKind::Identifier);
        } else {
            const OPERATORS: &[&str] = &[
                ">>>=", "<<=", ">>=", "==", "!=", "<=", ">=", "&&", "||", "++", "--",
                "+=", "-=", "*=", "/=", "%=", "=>", "->", "::", "<<", ">>", "??", "?.",
                "&=", "|=", "^=", "**",
            ];
            let remaining: String = chars[i..].iter().take(4).collect();
            let matched = OPERATORS.iter().find(|op| remaining.starts_with(**op));
            let count = matched.map(|op| op.chars().count()).unwrap_or(1);
            for _ in 0..count {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let symbol: String = chars[start..i].iter().collect();
            if !symbol.chars().all(|x| "(){}[];,.?:+-*/%!=<>|&^~".contains(x)) {
                return Err(LexError { message: format!("نشان ناشناخته: {symbol}"), line: start_line, column: start_column });
            }
            kind = TokenKind::Symbol;
        }

        let lexeme: String = chars[start..i].iter().collect();
        tokens.push(Token { kind, lexeme, line: start_line, column: start_column });
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{lex, TokenKind};

    #[test]
    fn recognizes_english_and_persian_keywords_as_same_tokens() {
        let english = lex("public class Player { void Start() {} }").unwrap();
        let persian = lex("همگانی رده بازیکن { تهی آغاز() {} }").unwrap();
        assert_eq!(english[0].kind, persian[0].kind);
        assert_eq!(english[1].kind, persian[1].kind);
        assert_eq!(english[4].kind, persian[4].kind);
    }

    #[test]
    fn keeps_persian_identifiers_and_tracks_positions() {
        let tokens = lex("رده بازیکن\n{ عدد جان = ۱۲; }").unwrap();
        assert_eq!(tokens[1].lexeme, "بازیکن");
        assert_eq!(tokens[2].line, 2);
    }

    #[test]
    fn supports_persian_and_arabic_indic_digits() {
        let tokens = lex("۱۲۳ ١٢٣ 123").unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 3);
    }

    #[test]
    fn skips_comments_and_reports_unclosed_strings() {
        assert_eq!(lex("// comment\nعدد x;").unwrap().len(), 3);
        assert!(lex("چاپ(\"ناتمام)").is_err());
    }
}
)));
    }

    #[test]
    fn supports_persian_and_arabic_indic_digits() {
        let tokens = lex("۱۲۳ ١٢٣ 123").unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 3);
    }

    #[test]
    fn skips_comments_and_reports_unclosed_strings() {
        assert_eq!(lex("// comment\nعدد x;").unwrap().len(), 3);
        assert!(lex("چاپ(\"ناتمام)").is_err());
    }
}
 && i + 1 < chars.len() && chars[i + 1] == '"') {
            let prefixed = c == '
            let mut closed = false;
            while i < chars.len() {
                let x = chars[i];
                if x == '\n' && quote == '\'' {
                    return Err(LexError { message: "نویسهٔ متنی نباید از خط بگذرد".into(), line: start_line, column: start_column });
                }
                advance(x, &mut line, &mut column);
                i += 1;
                if x == '\\' && i < chars.len() {
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                } else if x == quote {
                    closed = true;
                    break;
                }
            }
            if !closed {
                return Err(LexError { message: "رشته یا نویسه بسته نشده است".into(), line: start_line, column: start_column });
            }
            kind = if quote == '"' { TokenKind::StringLiteral } else { TokenKind::CharacterLiteral };
        } else if digit_value(c).is_some() {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() {
                if digit_value(chars[i]).is_some() {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '.' || chars[i] == '٫' {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '_' {
                    i += 1;
                    advance('_', &mut line, &mut column);
                } else { break; }
            }
            kind = TokenKind::Number;
        } else if ident_start(c) {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() && ident_continue(chars[i]) {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            kind = keyword(&word).map(TokenKind::Keyword).unwrap_or(TokenKind::Identifier);
        } else {
            const OPERATORS: &[&str] = &[
                ">>>=", "<<=", ">>=", "==", "!=", "<=", ">=", "&&", "||", "++", "--",
                "+=", "-=", "*=", "/=", "%=", "=>", "->", "::", "<<", ">>", "??", "?.",
                "&=", "|=", "^=", "**",
            ];
            let remaining: String = chars[i..].iter().take(4).collect();
            let matched = OPERATORS.iter().find(|op| remaining.starts_with(**op));
            let count = matched.map(|op| op.chars().count()).unwrap_or(1);
            for _ in 0..count {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let symbol: String = chars[start..i].iter().collect();
            if !symbol.chars().all(|x| "(){}[];,.?:+-*/%!=<>|&^~".contains(x)) {
                return Err(LexError { message: format!("نشان ناشناخته: {symbol}"), line: start_line, column: start_column });
            }
            kind = TokenKind::Symbol;
        }

        let lexeme: String = chars[start..i].iter().collect();
        tokens.push(Token { kind, lexeme, line: start_line, column: start_column });
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{lex, TokenKind};

    #[test]
    fn recognizes_english_and_persian_keywords_as_same_tokens() {
        let english = lex("public class Player { void Start() {} }").unwrap();
        let persian = lex("همگانی رده بازیکن { تهی آغاز() {} }").unwrap();
        assert_eq!(english[0].kind, persian[0].kind);
        assert_eq!(english[1].kind, persian[1].kind);
        assert_eq!(english[4].kind, persian[4].kind);
    }

    #[test]
    fn keeps_persian_identifiers_and_tracks_positions() {
        let tokens = lex("رده بازیکن\n{ عدد جان = ۱۲; }").unwrap();
        assert_eq!(tokens[1].lexeme, "بازیکن");
        assert_eq!(tokens[2].line, 2);
    }

    #[test]
    fn supports_persian_and_arabic_indic_digits() {
        let tokens = lex("۱۲۳ ١٢٣ 123").unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 3);
    }

    #[test]
    fn skips_comments_and_reports_unclosed_strings() {
        assert_eq!(lex("// comment\nعدد x;").unwrap().len(), 3);
        assert!(lex("چاپ(\"ناتمام)").is_err());
    }
}
;
            if prefixed {
                advance(c, &mut line, &mut column);
                i += 1;
            }
            let quote = if prefixed { '"' } else { c };
            i += 1;
            advance(quote, &mut line, &mut column);
            let mut closed = false;
            while i < chars.len() {
                let x = chars[i];
                if x == '\n' && quote == '\'' {
                    return Err(LexError { message: "نویسهٔ متنی نباید از خط بگذرد".into(), line: start_line, column: start_column });
                }
                advance(x, &mut line, &mut column);
                i += 1;
                if x == '\\' && i < chars.len() {
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                } else if x == quote {
                    closed = true;
                    break;
                }
            }
            if !closed {
                return Err(LexError { message: "رشته یا نویسه بسته نشده است".into(), line: start_line, column: start_column });
            }
            kind = if quote == '"' { TokenKind::StringLiteral } else { TokenKind::CharacterLiteral };
        } else if digit_value(c).is_some() {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() {
                if digit_value(chars[i]).is_some() {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '.' || chars[i] == '٫' {
                    i += 1;
                    advance(chars[i - 1], &mut line, &mut column);
                } else if chars[i] == '_' {
                    i += 1;
                    advance('_', &mut line, &mut column);
                } else { break; }
            }
            kind = TokenKind::Number;
        } else if ident_start(c) {
            i += 1;
            advance(c, &mut line, &mut column);
            while i < chars.len() && ident_continue(chars[i]) {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            kind = keyword(&word).map(TokenKind::Keyword).unwrap_or(TokenKind::Identifier);
        } else {
            const OPERATORS: &[&str] = &[
                ">>>=", "<<=", ">>=", "==", "!=", "<=", ">=", "&&", "||", "++", "--",
                "+=", "-=", "*=", "/=", "%=", "=>", "->", "::", "<<", ">>", "??", "?.",
                "&=", "|=", "^=", "**",
            ];
            let remaining: String = chars[i..].iter().take(4).collect();
            let matched = OPERATORS.iter().find(|op| remaining.starts_with(**op));
            let count = matched.map(|op| op.chars().count()).unwrap_or(1);
            for _ in 0..count {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let symbol: String = chars[start..i].iter().collect();
            if !symbol.chars().all(|x| "(){}[];,.?:+-*/%!=<>|&^~".contains(x)) {
                return Err(LexError { message: format!("نشان ناشناخته: {symbol}"), line: start_line, column: start_column });
            }
            kind = TokenKind::Symbol;
        }

        let lexeme: String = chars[start..i].iter().collect();
        tokens.push(Token { kind, lexeme, line: start_line, column: start_column });
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{lex, TokenKind};

    #[test]
    fn recognizes_english_and_persian_keywords_as_same_tokens() {
        let english = lex("public class Player { void Start() {} }").unwrap();
        let persian = lex("همگانی رده بازیکن { تهی آغاز() {} }").unwrap();
        assert_eq!(english[0].kind, persian[0].kind);
        assert_eq!(english[1].kind, persian[1].kind);
        assert_eq!(english[4].kind, persian[4].kind);
    }

    #[test]
    fn keeps_persian_identifiers_and_tracks_positions() {
        let tokens = lex("رده بازیکن\n{ عدد جان = ۱۲; }").unwrap();
        assert_eq!(tokens[1].lexeme, "بازیکن");
        assert_eq!(tokens[2].line, 2);
    }

    #[test]
    fn supports_persian_and_arabic_indic_digits() {
        let tokens = lex("۱۲۳ ١٢٣ 123").unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 3);
    }

    #[test]
    fn skips_comments_and_reports_unclosed_strings() {
        assert_eq!(lex("// comment\nعدد x;").unwrap().len(), 3);
        assert!(lex("چاپ(\"ناتمام)").is_err());
    }
}
