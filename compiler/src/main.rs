mod lexer;
mod parser;
mod ir;
mod ir_verify;
mod ir_opt;
mod semantic;
mod typecheck;
mod interpreter;
mod visual_graph;
mod language_server;

use std::{env, fs, process, time::Instant};

fn keyword(word: &str) -> Option<&'static str> {
    Some(match word {
        "استفاده" => "using",
        "خودکار" => "var",
        "همگانی" => "public",
        "نهان" => "private",
        "وابسته" => "protected",
        "رده" => "class",
        "ساختار" => "struct",
        "پیمان" => "interface",
        "تهی" => "void",
        "عدد" => "int",
        "اعشاری" => "float",
        "دوریز" => "double",
        "رشته" => "string",
        "نویسه" => "char",
        "درست‌نما" => "bool",
        "اگر" => "if",
        "وگرنه" => "else",
        "تاوقتی" => "while",
        "برای" => "for",
        "بازگردان" => "return",
        "نو" => "new",
        "این" => "this",
        "ایستا" => "static",
        "درست" => "true",
        "نادرست" => "false",
        "تهی‌ارجاع" => "null",
        "بشکن" => "break",
        "ادامه" => "continue",
        _ => return None,
    })
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric() || c == '\u{200c}'
}

// Normalize code identifiers while leaving strings, character literals and comments untouched.
fn normalize(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' {
            let quote = c;
            out.push(c);
            i += 1;
            while i < chars.len() {
                let x = chars[i];
                out.push(x);
                i += 1;
                if x == '\\' && i < chars.len() {
                    out.push(chars[i]);
                    i += 1;
                } else if x == quote {
                    break;
                }
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && (chars[i + 1] == '/' || chars[i + 1] == '*') {
            let block = chars[i + 1] == '*';
            out.push(c);
            out.push(chars[i + 1]);
            i += 2;
            if block {
                while i < chars.len() {
                    let x = chars[i];
                    out.push(x);
                    i += 1;
                    if x == '*' && i < chars.len() && chars[i] == '/' {
                        out.push('/');
                        i += 1;
                        break;
                    }
                }
            } else {
                while i < chars.len() && chars[i] != '\n' {
                    out.push(chars[i]);
                    i += 1;
                }
            }
            continue;
        }
        if is_ident_start(c) {
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_continue(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            out.push_str(keyword(&word).unwrap_or(&word));
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn source_position(source: &str, byte_offset: usize) -> (usize, usize) {
    let prefix = &source[..byte_offset.min(source.len())];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    (line, column)
}

fn check_delimiters(source: &str) -> Result<(), (String, usize, usize)> {
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut chars = source.char_indices().peekable();
    let mut quote: Option<(char, usize)> = None;
    let mut escaped = false;
    let mut line_comment = false;
    let mut block_comment: Option<usize> = None;

    while let Some((byte, c)) = chars.next() {
        let next = chars.peek().map(|(_, c)| *c);
        if line_comment {
            if c == '\n' { line_comment = false; }
            continue;
        }
        if block_comment.is_some() {
            if c == '*' && next == Some('/') {
                chars.next();
                block_comment = None;
            }
            continue;
        }
        if let Some((q, _)) = quote {
            if escaped { escaped = false; }
            else if c == '\\' { escaped = true; }
            else if c == q { quote = None; }
            continue;
        }
        if c == '/' && next == Some('/') {
            chars.next();
            line_comment = true;
            continue;
        }
        if c == '/' && next == Some('*') {
            chars.next();
            block_comment = Some(byte);
            continue;
        }
        if c == '"' || c == '\'' { quote = Some((c, byte)); continue; }
        if c == '(' || c == '{' || c == '[' {
            stack.push((c, byte));
        } else if c == ')' || c == '}' || c == ']' {
            let expected = match c { ')' => '(', '}' => '{', ']' => '[', _ => unreachable!() };
            match stack.pop() {
                Some((open, _)) if open == expected => {},
                Some((open, pos)) => {
                    let (line, column) = source_position(source, byte);
                    let (open_line, open_column) = source_position(source, pos);
                    return Err((format!("نشان پایانی با نشان آغازین «{open}» در خط {open_line}، ستون {open_column} سازگار نیست"), line, column));
                }
                None => {
                    let (line, column) = source_position(source, byte);
                    return Err((format!("نشان پایانی «{c}» آغازگر ندارد"), line, column));
                },
            }
        }
    }
    if let Some((open, pos)) = stack.pop() {
        let (line, column) = source_position(source, pos);
        return Err((format!("نشان آغازین «{open}» بسته نشده است"), line, column));
    }
    if let Some((_, start)) = quote {
        let (line, column) = source_position(source, start);
        return Err(("رشته یا نویسهٔ متنی بسته نشده است".into(), line, column));
    }
    if let Some(start) = block_comment {
        let (line, column) = source_position(source, start);
        return Err(("دیدگاه چندخطی بسته نشده است".into(), line, column));
    }
    Ok(())
}

pub(crate) fn compile_source(source: &str) -> Result<parser::Program, lexer::LexError> {
    let tokens = lexer::lex(source)?;
    check_delimiters(source).map_err(|(message, line, column)| lexer::LexError {
        message, line, column,
    })?;
    let program = parser::Parser::new(tokens).parse_program().map_err(|error| lexer::LexError {
        message: error.message, line: error.line, column: error.column,
    })?;
    semantic::validate(&program).map_err(|error| lexer::LexError {
        message: error.message, line: error.line, column: error.column,
    })?;
    typecheck::check(&program).map_err(|error| lexer::LexError {
        message: error.message, line: error.line, column: error.column,
    })?;
    Ok(program)
}

fn is_persian_source(source: &str) -> bool {
    source.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

fn token_label(kind: lexer::TokenKind, persian: bool) -> &'static str {
    match (kind, persian) {
        (lexer::TokenKind::Identifier, true) => "نام",
        (lexer::TokenKind::Keyword(_), true) => "واژه‌کلیدی",
        (lexer::TokenKind::Number, true) => "عدد",
        (lexer::TokenKind::StringLiteral, true) => "رشته",
        (lexer::TokenKind::CharacterLiteral, true) => "نویسه",
        (lexer::TokenKind::Symbol, true) => "نشانه",
        (lexer::TokenKind::Identifier, false) => "identifier",
        (lexer::TokenKind::Keyword(_), false) => "keyword",
        (lexer::TokenKind::Number, false) => "number",
        (lexer::TokenKind::StringLiteral, false) => "string",
        (lexer::TokenKind::CharacterLiteral, false) => "character",
        (lexer::TokenKind::Symbol, false) => "symbol",
    }
}

fn usage() {
    eprintln!("Raphoc compiler foundation / راهنمای مترجم رافوک\n\nEnglish commands:\n  raphoc normalize <source-file>\n  raphoc tokens <source-file>\n  raphoc parse <source-file>\n  raphoc check <source-file>\n  raphoc run <source-file>\n  raphoc bench <source-file> [iterations]\n  raphoc ir <source-file>\n  raphoc opt <source-file>
  raphoc graph <graph-file>
  raphoc graph-source <graph-file>
  raphoc graph-ir <graph-file>
  raphoc graph-opt <graph-file>
  raphoc source-to-graph <source-file>\n\nفرمان‌های فارسی:\n  raphoc همسان‌سازی <پرونده>\n  raphoc واژه‌ها <پرونده>\n  raphoc درخت <پرونده>\n  raphoc بررسی <پرونده>\n  raphoc اجرا <پرونده>\n  raphoc بنچمارک <پرونده> [تکرارها]\n  raphoc میانی <پرونده>\n  raphoc بهینه <پرونده>
  raphoc گراف <پرونده>
  raphoc گراف-منبع <پرونده>
  raphoc گراف-میانی <پرونده>
  raphoc گراف-بهینه <پرونده>
  raphoc متن-به-گراف <پرونده>");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).is_some_and(|command| command == "lsp") {
        language_server::run();
        return;
    }
    if args.len() < 3 || args.len() > 4 ||
        (args.len() == 4 && !matches!(args[1].as_str(), "bench" | "بنچمارک")) {
        usage();
        process::exit(2);
    }
    let command = &args[1];
    let iterations = if args.len() == 4 {
        match args[3].parse::<usize>() {
            Ok(value) if (1..=1_000_000).contains(&value) => value,
            _ => { eprintln!("benchmark iterations must be between 1 and 1,000,000"); process::exit(2); }
        }
    } else { 1_000 };
    let source = match fs::read_to_string(&args[2]) {
        Ok(s) => s,
        Err(e) => { eprintln!("raphoc: cannot read {}: {e}", args[2]); process::exit(1); }
    };
    match command.as_str() {
        "normalize" | "همسان‌سازی" => print!("{}", normalize(&source)),
        "source-to-graph" | "متن-به-گراف" => match compile_source(&source) {
            Ok(program) => {
                let language = if is_persian_source(&source) { "fa" } else { "en" };
                match visual_graph::source_to_graph(&program, language) {
                    Ok(graph) => print!("{graph}"),
                    Err(error) => { eprintln!("Source-to-graph conversion failed: {}", error.message); process::exit(1); }
                }
            }
            Err(error) => {
                eprintln!("Source compilation failed at {}:{}: {}", error.line, error.column, error.message);
                process::exit(1);
            }
        },
        "graph-source" | "گراف-منبع" => match visual_graph::lower_to_source(&source) {
            Ok(generated) => print!("{generated}"),
            Err(error) => { eprintln!("Graph lowering failed: {}", error.message); process::exit(1); }
        },
        "graph" | "گراف" => match visual_graph::lower_to_source(&source) {
            Ok(generated) => match compile_source(&generated) {
                Ok(program) => println!("{program:#?}"),
                Err(error) => {
                    eprintln!("Generated graph source failed at {}:{}: {}", error.line, error.column, error.message);
                    process::exit(1);
                }
            },
            Err(error) => { eprintln!("Graph lowering failed: {}", error.message); process::exit(1); }
        },
        "graph-ir" | "گراف-میانی" => match visual_graph::lower_to_source(&source) {
            Ok(generated) => match compile_source(&generated) {
                Ok(program) => {
                    let module = ir::lower(&program);
                    if let Err(error) = ir_verify::verify(&module) {
                        eprintln!("Graph IR verification failed in {}: {}", error.function, error.message);
                        process::exit(1);
                    }
                    println!("{module:#?}");
                }
                Err(error) => {
                    eprintln!("Generated graph source failed at {}:{}: {}", error.line, error.column, error.message);
                    process::exit(1);
                }
            },
            Err(error) => { eprintln!("Graph lowering failed: {}", error.message); process::exit(1); }
        },
        "graph-opt" | "گراف-بهینه" => match visual_graph::lower_to_source(&source) {
            Ok(generated) => match compile_source(&generated) {
                Ok(program) => {
                    let mut module = ir::lower(&program);
                    if let Err(error) = ir_verify::verify(&module) {
                        eprintln!("Graph IR verification failed in {}: {}", error.function, error.message);
                        process::exit(1);
                    }
                    ir_opt::optimize(&mut module);
                    if let Err(error) = ir_verify::verify(&module) {
                        eprintln!("Optimized graph IR verification failed in {}: {}", error.function, error.message);
                        process::exit(1);
                    }
                    println!("{module:#?}");
                }
                Err(error) => {
                    eprintln!("Generated graph source failed at {}:{}: {}", error.line, error.column, error.message);
                    process::exit(1);
                }
            },
            Err(error) => { eprintln!("Graph lowering failed: {}", error.message); process::exit(1); }
        },
        "tokens" | "واژه‌ها" => match lexer::lex(&source) {
            Ok(tokens) => {
                let persian = is_persian_source(&source);
                for token in tokens {
                    println!("{}:{}\t{}\t{}", token.line, token.column, token_label(token.kind, persian), token.lexeme);
                }
            }
            Err(error) => {
                eprintln!("{}:{}:{}: {}", args[2], error.line, error.column, error.message);
                process::exit(1);
            }
        },
        "parse" | "درخت" => match lexer::lex(&source) {
            Ok(tokens) => match parser::Parser::new(tokens).parse_program() {
                Ok(program) => println!("{program:#?}"),
                Err(error) => {
                    eprintln!("{}:{}:{}: {}", args[2], error.line, error.column, error.message);
                    process::exit(1);
                }
            },
            Err(error) => {
                eprintln!("{}:{}:{}: {}", args[2], error.line, error.column, error.message);
                process::exit(1);
            }
        },
        "run" | "اجرا" => match compile_source(&source) {
            Ok(program) => {
                let module = ir::lower(&program);
                if let Err(error) = ir_verify::verify(&module) {
                    eprintln!("IR verification failed in {}: {}", error.function, error.message);
                    process::exit(1);
                }
                match interpreter::run(&module) {
                    Ok(output) => print!("{output}"),
                    Err(error) => { eprintln!("Runtime error: {}", error.message); process::exit(1); }
                }
            },
            Err(e) => { eprintln!("{}:{}:{}: {}", args[2], e.line, e.column, e.message); process::exit(1); }
        },
        "bench" | "بنچمارک" => match compile_source(&source) {
            Ok(program) => {
                let module = ir::lower(&program);
                if let Err(error) = ir_verify::verify(&module) {
                    eprintln!("IR verification failed in {}: {}", error.function, error.message);
                    process::exit(1);
                }
                for _ in 0..10 {
                    if let Err(error) = interpreter::run(&module) {
                        eprintln!("Benchmark execution failed: {}", error.message);
                        process::exit(1);
                    }
                }
                let mut samples = Vec::with_capacity(5);
                let mut output_bytes = 0usize;
                for _ in 0..5 {
                    let start = Instant::now();
                    for _ in 0..iterations {
                        match interpreter::run(&module) {
                            Ok(output) => { output_bytes = output.len(); std::hint::black_box(output); }
                            Err(error) => { eprintln!("Benchmark execution failed: {}", error.message); process::exit(1); }
                        }
                    }
                    samples.push(start.elapsed().as_nanos() / iterations as u128);
                }
                samples.sort_unstable();
                println!("benchmark,raphoc-ir-interpreter");
                println!("source,{}", args[2]);
                println!("iterations_per_sample,{iterations}");
                println!("warmup_runs,10");
                println!("samples,5");
                println!("min_ns_per_run,{}", samples[0]);
                println!("median_ns_per_run,{}", samples[2]);
                println!("max_ns_per_run,{}", samples[4]);
                println!("output_bytes,{output_bytes}");
            },
            Err(e) => { eprintln!("{}:{}:{}: {}", args[2], e.line, e.column, e.message); process::exit(1); }
        },
        "ir" | "میانی" => match compile_source(&source) {
            Ok(program) => {
                let module = ir::lower(&program);
                if let Err(error) = ir_verify::verify(&module) {
                    eprintln!("IR verification failed in {}: {}", error.function, error.message);
                    process::exit(1);
                }
                println!("{module:#?}");
            },
            Err(e) => { eprintln!("{}:{}:{}: {}", args[2], e.line, e.column, e.message); process::exit(1); }
        },
        "opt" | "بهینه" => match compile_source(&source) {
            Ok(program) => {
                let mut module = ir::lower(&program);
                if let Err(error) = ir_verify::verify(&module) {
                    eprintln!("IR verification failed in {}: {}", error.function, error.message);
                    process::exit(1);
                }
                ir_opt::optimize(&mut module);
                if let Err(error) = ir_verify::verify(&module) {
                    eprintln!("Optimized IR verification failed in {}: {}", error.function, error.message);
                    process::exit(1);
                }
                println!("{module:#?}");
            },
            Err(e) => { eprintln!("{}:{}:{}: {}", args[2], e.line, e.column, e.message); process::exit(1); }
        },
        "check" | "بررسی" => match compile_source(&source) {
            Ok(_) => {
                if is_persian_source(&source) {
                    println!("بررسی انجام شد: ساختار برنامه در بخش پیاده‌سازی‌شده درست است.");
                } else {
                    println!("{}: syntax is valid for the implemented language subset", args[2]);
                }
            },
            Err(e) => { eprintln!("{}:{}:{}: {}", args[2], e.line, e.column, e.message); process::exit(1); }
        },
        _ => { usage(); process::exit(2); }
    }
}


#[cfg(test)]
mod tests {
    use super::{check_delimiters, is_persian_source, normalize, source_position, token_label};

    #[test]
    fn detects_persian_source_and_localizes_token_labels() {
        assert!(is_persian_source("همگانی رده برنامه"));
        assert!(!is_persian_source("public class Program"));
        assert_eq!(token_label(crate::lexer::TokenKind::Keyword("class"), true), "واژه‌کلیدی");
    }

    #[test]
    fn normalizes_persian_keywords() {
        let source = "همگانی رده بازیکن { تهی آغاز() { اگر (درست) { بازگردان; } } }";
        let result = normalize(source);
        assert!(result.contains("public class بازیکن"));
        assert!(result.contains("void آغاز()"));
        assert!(result.contains("if (true)"));
        assert!(result.contains("return;"));
    }

    #[test]
    fn leaves_strings_and_comments_untouched() {
        let source = r#"چاپ("همگانی رده"); // اگر بازگردان
/* تهی کلاس */"#;
        let result = normalize(source);
        assert!(result.contains(r#"چاپ("همگانی رده")"#));
        assert!(result.contains("// اگر بازگردان"));
        assert!(result.contains("/* تهی کلاس */"));
    }

    #[test]
    fn recognizes_zero_width_non_joiner_in_identifiers() {
        let source = "درست‌نما مقدار = درست;";
        let result = normalize(source);
        assert_eq!(result, "bool مقدار = true;");
    }

    #[test]
    fn accepts_balanced_delimiters_and_ignores_literals() {
        assert!(check_delimiters(r#"تابع() { چاپ("}"); /* ] */ }"#).is_ok());
    }

    #[test]
    fn reports_delimiter_errors_with_line_and_unicode_column() {
        let error = check_delimiters("\n  رده(]").unwrap_err();
        assert_eq!((error.1, error.2), (2, 7));
    }

    #[test]
    fn reports_unclosed_delimiter_at_its_opening_position() {
        let error = check_delimiters("\n  رده {").unwrap_err();
        assert_eq!((error.1, error.2), (2, 7));
    }

    #[test]
    fn converts_byte_offsets_to_unicode_character_columns() {
        let source = "الف\n  رده";
        let offset = source.find("رده").unwrap();
        assert_eq!(source_position(source, offset), (2, 3));
    }

    #[test]
    fn rejects_mismatched_delimiters() {
        assert!(check_delimiters("تابع(]").is_err());
    }

    #[test]
    fn rejects_unterminated_string() {
        assert!(check_delimiters(r#"چاپ("درود)"#).is_err());
    }

    #[test]
    fn locates_unterminated_string_at_its_opening_quote() {
        let error = check_delimiters("\n  چاپ(\"متن").unwrap_err();
        assert_eq!((error.1, error.2), (2, 6));
    }

    #[test]
    fn locates_unterminated_block_comment_at_its_opening_delimiter() {
        let error = check_delimiters("\n  /* دیدگاه").unwrap_err();
        assert_eq!((error.1, error.2), (2, 3));
    }
}
