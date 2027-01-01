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
        "var" | "خودکار" => "var",
        "public" | "همگانی" => "public",
        "private" | "نهان" => "private",
        "protected" | "وابسته" => "protected",
        "class" | "رده" => "class",
        "struct" | "ساختار" => "struct",
        "interface" | "پیمان" => "interface",
        "implements" | "پیاده‌سازی" => "implements",
        "void" | "تهی" => "void",
        "int" | "عدد" => "int",
        "float" | "اعشاری" => "float",
        "double" | "دوریز" => "double",
        "string" | "رشته" => "string",
        "char" | "نویسه" => "char",
        "bool" | "درست‌نما" => "bool",
        "if" | "اگر" => "if",
        "else" | "وگرنه" => "else",
        "while" | "تاوقتی" => "while",
        "do" | "انجام" => "do",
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

fn radix_digit(c: char, radix: u32) -> bool {
    digit_value(c).is_some_and(|digit| digit.to_digit(10).is_some_and(|value| value < radix))
        || (radix == 16 && c.is_ascii_hexdigit())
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
            let mut character_units = 0usize;
            while i < chars.len() {
                let x = chars[i];
                if x == quote {
                    advance(x, &mut line, &mut column);
                    i += 1;
                    closed = true;
                    break;
                }
                if x == '\n' && quote == '\'' {
                    return Err(LexError { message: "نویسهٔ متنی نباید از خط بگذرد".into(), line: start_line, column: start_column });
                }
                if x == '\\' {
                    if i + 1 >= chars.len() || (quote == '\'' && chars[i + 1] == '\n') {
                        return Err(LexError { message: "دنبالهٔ گریز در نویسهٔ متنی کامل نیست".into(), line, column });
                    }
                    advance(x, &mut line, &mut column);
                    i += 1;
                    let unicode_escape = chars[i] == 'u' && i + 1 < chars.len() && chars[i + 1] == '{';
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                    if unicode_escape {
                        advance(chars[i], &mut line, &mut column);
                        i += 1;
                        while i < chars.len() && chars[i] != '}' && chars[i] != quote && chars[i] != '\n' {
                            advance(chars[i], &mut line, &mut column);
                            i += 1;
                        }
                        if i < chars.len() && chars[i] == '}' {
                            advance(chars[i], &mut line, &mut column);
                            i += 1;
                        }
                    }
                } else {
                    advance(x, &mut line, &mut column);
                    i += 1;
                }
                if quote == '\'' {
                    character_units += 1;
                    if character_units > 1 {
                        return Err(LexError { message: "نویسهٔ متنی باید دقیقاً یک نویسه یا دنبالهٔ گریز داشته باشد".into(), line: start_line, column: start_column });
                    }
                }
            }
            if !closed {
                return Err(LexError { message: "رشته یا نویسه بسته نشده است".into(), line: start_line, column: start_column });
            }
            if quote == '\'' && character_units != 1 {
                return Err(LexError { message: "نویسهٔ متنی باید دقیقاً یک نویسه یا دنبالهٔ گریز داشته باشد".into(), line: start_line, column: start_column });
            }
            kind = if quote == '"' { TokenKind::StringLiteral } else { TokenKind::CharacterLiteral };
        } else if c == '0' && i + 1 < chars.len() && matches!(chars[i + 1], 'x' | 'X' | 'b' | 'B' | 'o' | 'O') {
            let radix = match chars[i + 1].to_ascii_lowercase() { 'x' => 16, 'b' => 2, 'o' => 8, _ => unreachable!() };
            advance(chars[i], &mut line, &mut column);
            advance(chars[i + 1], &mut line, &mut column);
            i += 2;
            let digits_start = i;
            while i < chars.len() {
                if radix_digit(chars[i], radix) {
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                } else if chars[i] == '_' {
                    let previous_is_digit = i > digits_start && radix_digit(chars[i - 1], radix);
                    let next_is_digit = i + 1 < chars.len() && radix_digit(chars[i + 1], radix);
                    if !previous_is_digit || !next_is_digit {
                        return Err(LexError { message: "جداکنندهٔ زیرخط باید میان دو رقم معتبر قرار گیرد".into(), line, column });
                    }
                    advance(chars[i], &mut line, &mut column);
                    i += 1;
                } else {
                    break;
                }
            }
            if i == digits_start {
                return Err(LexError { message: "عدد مبنایی باید دست‌کم یک رقم معتبر داشته باشد".into(), line: start_line, column: start_column });
            }
            if i < chars.len() && matches!(chars[i], 'l' | 'L') {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            if i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                return Err(LexError { message: "رقم یا پسوند با مبنای عدد سازگار نیست".into(), line, column });
            }
            kind = TokenKind::Number;
        } else if digit_value(c).is_some() {
            let mut seen_decimal = false;
            let mut seen_exponent = false;
            while i < chars.len() {
                let current = chars[i];
                if digit_value(current).is_some() {
                    advance(current, &mut line, &mut column);
                    i += 1;
                } else if current == '_' {
                    let previous_is_digit = i > start && digit_value(chars[i - 1]).is_some();
                    let next_is_digit = i + 1 < chars.len() && digit_value(chars[i + 1]).is_some();
                    if !previous_is_digit || !next_is_digit {
                        return Err(LexError {
                            message: "جداکنندهٔ زیرخط باید میان دو رقم باشد".into(),
                            line,
                            column,
                        });
                    }
                    advance(current, &mut line, &mut column);
                    i += 1;
                } else if current == '.' || current == '٫' {
                    if seen_decimal || seen_exponent {
                        return Err(LexError {
                            message: "عدد دارای جداکنندهٔ اعشاری نامعتبر است".into(),
                            line,
                            column,
                        });
                    }
                    seen_decimal = true;
                    advance(current, &mut line, &mut column);
                    i += 1;
                } else if current == 'e' || current == 'E' {
                    if seen_exponent {
                        return Err(LexError {
                            message: "عدد دارای توان تکراری است".into(),
                            line,
                            column,
                        });
                    }
                    seen_exponent = true;
                    advance(current, &mut line, &mut column);
                    i += 1;
                    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                        advance(chars[i], &mut line, &mut column);
                        i += 1;
                    }
                    if i >= chars.len() || digit_value(chars[i]).is_none() {
                        return Err(LexError {
                            message: "توان عدد باید دست‌کم یک رقم داشته باشد".into(),
                            line,
                            column,
                        });
                    }
                } else {
                    break;
                }
            }
            let suffix_start = i;
            while i < chars.len() && matches!(chars[i], 'f' | 'F' | 'd' | 'D' | 'u' | 'U' | 'l' | 'L') {
                advance(chars[i], &mut line, &mut column);
                i += 1;
            }
            let suffix: String = chars[suffix_start..i].iter().collect();
            let lower_suffix = suffix.to_ascii_lowercase();
            let valid_suffix = if lower_suffix.is_empty() {
                true
            } else if lower_suffix == "f" || lower_suffix == "d" {
                !lower_suffix.is_empty()
            } else {
                !seen_decimal && !seen_exponent && lower_suffix == "l"
            };
            if !valid_suffix {
                return Err(LexError {
                    message: "پسوند عددی تکراری یا ناسازگار است".into(),
                    line: start_line,
                    column: start_column,
                });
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
            let raw_symbol: String = chars[start..i].iter().collect();
            let symbol = if raw_symbol == "؟" { "?".to_string() } else { raw_symbol };
            if !symbol.chars().all(|x| "(){}[];,.?:+-*/%!=<>|&^~،؛".contains(x)) {
                return Err(LexError { message: format!("نشان ناشناخته: {symbol}"), line: start_line, column: start_column });
            }
            kind = TokenKind::Symbol;
        }

        let raw_lexeme: String = chars[start..i].iter().collect();
        let lexeme = if raw_lexeme == "؟" { "?".to_string() } else { raw_lexeme };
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
    fn maps_the_full_initial_persian_keyword_set() {
        let pairs = [
            ("using", "استفاده"), ("public", "همگانی"), ("private", "نهان"),
            ("protected", "وابسته"), ("class", "رده"), ("struct", "ساختار"),
            ("interface", "پیمان"), ("implements", "پیاده‌سازی"), ("void", "تهی"), ("int", "عدد"),
            ("float", "اعشاری"), ("double", "دوریز"), ("string", "رشته"),
            ("char", "نویسه"), ("bool", "درست‌نما"), ("var", "خودکار"), ("if", "اگر"),
            ("else", "وگرنه"), ("while", "تاوقتی"), ("for", "برای"),
            ("return", "بازگردان"), ("new", "نو"), ("this", "این"),
            ("static", "ایستا"), ("true", "درست"), ("false", "نادرست"),
            ("null", "تهی‌ارجاع"), ("break", "بشکن"), ("continue", "ادامه"),
        ];
        for (english, persian) in pairs {
            let left = lex(english).unwrap();
            let right = lex(persian).unwrap();
            assert_eq!(left[0].kind, right[0].kind, "keyword mismatch: {english}");
        }
    }

    #[test]
    fn normalizes_persian_question_mark_to_conditional_operator() {
        let tokens = lex("درست؟ ۱ : ۲").unwrap();
        assert_eq!(tokens[1].lexeme, "?");
        assert_eq!(tokens[1].kind, TokenKind::Symbol);
    }

    #[test]
    fn keeps_persian_identifiers_and_tracks_positions() {
        let tokens = lex("رده بازیکن\n{ عدد جان = ۱۲; }").unwrap();
        assert_eq!(tokens[1].lexeme, "بازیکن");
        assert_eq!(tokens[2].line, 2);
    }

    #[test]
    fn rejects_malformed_decimal_and_exponent_literals() {
        for source in ["1.2.3", "1e", "1e+", "1e2e3", "1_", "1__2"] {
            assert!(lex(source).is_err(), "accepted malformed number: {source}");
        }
    }

    #[test]
    fn accepts_valid_exponents_and_digit_separators() {
        assert!(lex("1_000.25e-2 ۱۲٫۵e+۲").is_ok());
    }

    #[test]
    fn accepts_supported_numeric_suffixes() {
        assert!(lex("12L 1.5f 2e3D").is_ok());
    }

    #[test]
    fn rejects_repeated_or_incompatible_numeric_suffixes() {
        for source in ["12u", "12UL", "12lu", "12uu", "12ll", "12ulul", "1.5u", "2e3L", "1.0fd", "3ff"] {
            assert!(lex(source).is_err(), "accepted invalid numeric suffix: {source}");
        }
    }

    #[test]
    fn accepts_single_scalar_and_escaped_character_literals() {
        assert!(lex("'a' 'ش' '\\n' '\\\\'").is_ok());
    }

    #[test]
    fn rejects_empty_and_multi_character_literals() {
        for source in ["''", "'ab'", "'سلام'"] {
            assert!(lex(source).is_err(), "accepted invalid character literal: {source}");
        }
    }

    #[test]
    fn rejects_escaped_newline_in_character_literals() {
        assert!(lex("'\\\n'").is_err());
    }

    #[test]
    fn recognizes_float_suffix_and_interpolated_strings() {
        let tokens = lex(r#"عدد سرعت = 5f; رشته نام = $"درود {بازیکن}";"#).unwrap();
        assert_eq!(tokens.iter().filter(|t| t.kind == TokenKind::Number).count(), 1);
        assert!(tokens.iter().any(|t| t.kind == TokenKind::StringLiteral && t.lexeme.starts_with("$")));
    }

    #[test]
    fn recognizes_binary_octal_and_hexadecimal_integer_literals() {
        let tokens = lex("0b1010 0o17 0xFF 0X1a 0b10_01 0xFFL").unwrap();
        let numbers: Vec<_> = tokens.iter().filter(|token| token.kind == TokenKind::Number).map(|token| token.lexeme.as_str()).collect();
        assert_eq!(numbers, vec!["0b1010", "0o17", "0xFF", "0X1a", "0b10_01", "0xFFL"]);
    }

    #[test]
    fn rejects_invalid_base_prefixed_integer_literals() {
        for source in ["0x", "0b2", "0o8", "0xGG", "0b102", "0x_FF", "0xFF_"] {
            assert!(lex(source).is_err(), "accepted invalid based integer: {source}");
        }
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
    #[test]
    fn recognizes_bitwise_shift_and_compound_assignment_tokens() {
        let tokens = lex("a & b | c ^ d << 2 >> 1; a &= 3; a |= 4; a ^= 5; a <<= 1; a >>= 2; ~a;").unwrap();
        let symbols: Vec<_> = tokens.iter().filter(|token| token.kind == TokenKind::Symbol).map(|token| token.lexeme.as_str()).collect();
        for operator in ["&", "|", "^", "<<", ">>", "&=", "|=", "^=", "<<=", ">>=", "~"] {
            assert!(symbols.contains(&operator), "missing operator token {operator}");
        }
    }

}
