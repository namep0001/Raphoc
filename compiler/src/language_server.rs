use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, BufRead, Read, Write};

#[derive(Clone, Default)]
struct Document {
    text: String,
    version: i64,
}

fn position_to_offset(text: &str, line: usize, character: usize) -> usize {
    let mut offset = 0;
    for (index, part) in text.split_inclusive('\n').enumerate() {
        if index == line {
            let mut utf16 = 0;
            for (byte, ch) in part.char_indices() {
                if utf16 >= character { return offset + byte; }
                utf16 += ch.len_utf16();
                if utf16 > character { return offset + byte + ch.len_utf8(); }
            }
            return offset + part.trim_end_matches('\n').len();
        }
        offset += part.len();
    }
    text.len()
}

fn offset_to_position(text: &str, offset: usize) -> (usize, usize) {
    let safe = offset.min(text.len());
    let prefix = &text[..safe];
    let line = prefix.bytes().filter(|b| *b == b'\n').count();
    let column = prefix.rsplit('\n').next().unwrap_or("").encode_utf16().count();
    (line, column)
}

fn word_char(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric() || ch == '\u{200c}'
}

fn prefix_at(text: &str, offset: usize) -> (usize, String) {
    let safe = offset.min(text.len());
    let mut start = safe;
    for (index, ch) in text[..safe].char_indices().rev() {
        if word_char(ch) { start = index; } else { break; }
    }
    (start, text[start..safe].to_string())
}

fn keyword_items() -> Vec<(&'static str, &'static str)> {
    vec![
        ("using", "Import a namespace or module"), ("استفاده", "وارد کردن فضای نام یا پیمانه"),
        ("var", "Declare an inferred local variable"), ("خودکار", "تعریف متغیر با گونهٔ استنباط‌شده"),
        ("public", "Public visibility"), ("همگانی", "دسترسی همگانی"),
        ("private", "Private visibility"), ("نهان", "دسترسی خصوصی"),
        ("protected", "Protected visibility"), ("وابسته", "دسترسی محافظت‌شده"),
        ("class", "Declare a class"), ("رده", "تعریف رده"),
        ("struct", "Declare a structure"), ("ساختار", "تعریف ساختار"),
        ("interface", "Declare an interface"), ("پیمان", "تعریف پیمان"),
        ("implements", "Implement interface contracts"), ("پیاده‌سازی", "پیاده‌سازی قراردادهای پیمان"),
        ("void", "Function returns no value"), ("تهی", "تابع بدون مقدار بازگشتی"),
        ("int", "32-bit integer type"), ("عدد", "گونهٔ عدد صحیح"),
        ("float", "Single-precision floating-point type"), ("اعشاری", "گونهٔ اعشاری"),
        ("double", "Double-precision floating-point type"), ("دوریز", "گونهٔ اعشاری با دقت دوگانه"),
        ("string", "Text type"), ("رشته", "گونهٔ متن"),
        ("char", "Character type"), ("نویسه", "گونهٔ نویسه"),
        ("bool", "Boolean type"), ("درست‌نما", "گونهٔ بولی"),
        ("if", "Conditional branch"), ("اگر", "شرط"),
        ("else", "Alternative branch"), ("وگرنه", "شاخهٔ جایگزین"),
        ("while", "Repeat while a condition is true"), ("تاوقتی", "تکرار تا زمانی که شرط درست است"),
        ("for", "Counted loop"), ("برای", "حلقهٔ شمارشی"),
        ("return", "Return from the current function"), ("بازگردان", "بازگشت از تابع"),
        ("new", "Construct a new value"), ("نو", "ساخت مقدار تازه"),
        ("this", "Current instance"), ("این", "نمونهٔ کنونی"),
        ("static", "Static member"), ("ایستا", "عضو ایستا"),
        ("true", "Boolean true"), ("درست", "درست"),
        ("false", "Boolean false"), ("نادرست", "نادرست"),
        ("null", "Null reference"), ("تهی‌ارجاع", "ارجاع تهی"),
        ("break", "Exit the current loop"), ("بشکن", "خروج از حلقه"),
        ("continue", "Continue with the next loop iteration"), ("ادامه", "رفتن به تکرار بعدی حلقه"),
    ]
}

fn diagnostic_column_utf16(text: &str, line: usize, one_based_column: usize) -> usize {
    text.lines().nth(line).unwrap_or("")
        .chars().take(one_based_column.saturating_sub(1)).collect::<String>()
        .encode_utf16().count()
}

fn publish_diagnostics(uri: &str, document: &Document) -> Value {
    let diagnostics = match crate::compile_source(&document.text) {
        Ok(_) => Vec::new(),
        Err(error) => {
            let line = error.line.saturating_sub(1);
            let character = diagnostic_column_utf16(&document.text, line, error.column);
            vec![json!({
                "range": {
                    "start": {"line": line, "character": character},
                    "end": {"line": line, "character": character + 1}
                },
                "severity": 1,
                "source": "raphoc",
                "code": "compile",
                "message": error.message
            })]
        }
    };
    json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":document.version,"diagnostics":diagnostics}})
}

fn completion(document: &Document, params: &Value) -> Value {
    let position = &params["position"];
    let line = position["line"].as_u64().unwrap_or(0) as usize;
    let character = position["character"].as_u64().unwrap_or(0) as usize;
    let offset = position_to_offset(&document.text, line, character);
    let (start, prefix) = prefix_at(&document.text, offset);
    let (start_line, start_character) = offset_to_position(&document.text, start);
    let before_prefix = &document.text[..start];
    let member_receiver = before_prefix.trim_end().strip_suffix('.').map(|left| {
        left.trim_end().chars().rev().take_while(|c| word_char(*c)).collect::<String>().chars().rev().collect::<String>()
    }).filter(|name| !name.is_empty());
    let member_context = member_receiver.is_some();
    let mut items = Vec::new();

    for (word, detail) in keyword_items() {
        if !member_context && (prefix.is_empty() || word.starts_with(&prefix) || word.to_lowercase().starts_with(&prefix.to_lowercase())) {
            items.push(json!({
                "label": word, "kind": 14, "detail": detail,
                "filterText": word, "insertText": word,
                "textEdit": {"range":{
                    "start":{"line":start_line,"character":start_character},
                    "end":{"line":line,"character":character}
                },"newText":word}
            }));
        }
    }

    if !member_context { if let Ok(tokens) = crate::lexer::lex(&document.text) {
        let mut seen = std::collections::HashSet::new();
        for token in tokens {
            if matches!(token.kind, crate::lexer::TokenKind::Identifier)
                && token.lexeme != prefix
                && (prefix.is_empty() || token.lexeme.starts_with(&prefix))
                && seen.insert(token.lexeme.clone())
            {
                items.push(json!({
                    "label": token.lexeme, "kind": 6, "detail": "Identifier in this document",
                    "filterText": token.lexeme, "insertText": token.lexeme,
                    "textEdit": {"range":{
                        "start":{"line":start_line,"character":start_character},
                        "end":{"line":line,"character":character}
                    },"newText":token.lexeme}
                }));
            }
        }
    } }
    if let Some(receiver) = member_receiver {
        if let Ok(tokens) = crate::lexer::lex(&document.text) {
            let mut receiver_type = None;
            for (index, token) in tokens.iter().enumerate() {
                if token.kind == crate::lexer::TokenKind::Identifier && token.lexeme == receiver {
                    if let Some(previous) = index.checked_sub(1).and_then(|i| tokens.get(i)) {
                        if previous.kind == crate::lexer::TokenKind::Identifier
                            || matches!(previous.kind, crate::lexer::TokenKind::Keyword("int" | "float" | "double" | "string" | "char" | "bool")) {
                            receiver_type = Some(previous.lexeme.clone());
                        }
                    }
                }
            }
            if let Some(type_name) = receiver_type {
                let probe_source = format!("{}__raphoc_completion__;{}", &document.text[..start], &document.text[offset..]);
                if let Ok(parsed_tokens) = crate::lexer::lex(&probe_source) {
                    if let Ok(program) = crate::parser::Parser::new(parsed_tokens).parse_program() {
                        for item in program.items {
                            let (name, members) = match item {
                                crate::parser::Item::Class { name, members, .. }
                                | crate::parser::Item::Struct { name, members, .. }
                                | crate::parser::Item::Interface { name, members, .. } => (name, members),
                                _ => continue,
                            };
                            if name != type_name { continue; }
                            for member in members {
                                let (member_name, kind, detail) = match member {
                                    crate::parser::Member::Field { name, ty, .. } => (name, 5, format!("Field: {ty}")),
                                    crate::parser::Member::Property { name, ty, .. } => (name, 10, format!("Property: {ty}")),
                                    crate::parser::Member::Method(function) => (function.name, 2, format!("Method: {}({})", function.return_type, function.parameters.iter().map(|p| format!("{} {}", p.ty, p.name)).collect::<Vec<_>>().join(", "))),
                                    crate::parser::Member::Constructor { .. } => continue,
                                };
                                if prefix.is_empty() || member_name.starts_with(&prefix) {
                                    items.push(json!({
                                        "label":member_name,"kind":kind,"detail":detail,
                                        "filterText":member_name,"insertText":member_name,
                                        "textEdit":{"range":{
                                            "start":{"line":start_line,"character":start_character},
                                            "end":{"line":line,"character":character}
                                        },"newText":member_name}
                                    }));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for (word, detail) in [("print", "Write a value to standard output"), ("چاپ", "نوشتن مقدار در خروجی")] {
        if !member_context && (prefix.is_empty() || word.starts_with(&prefix)) {
            items.push(json!({
                "label":word,"kind":3,"detail":detail,"insertText":word,
                "textEdit":{"range":{
                    "start":{"line":start_line,"character":start_character},
                    "end":{"line":line,"character":character}
                },"newText":word}
            }));
        }
    }
    json!({"isIncomplete":false,"items":items})
}

fn hover(document: &Document, params: &Value) -> Value {
    let position = &params["position"];
    let line = position["line"].as_u64().unwrap_or(0) as usize;
    let character = position["character"].as_u64().unwrap_or(0) as usize;
    let offset = position_to_offset(&document.text, line, character);
    let (start, prefix) = prefix_at(&document.text, offset);
    let end = document.text[start..].char_indices().find(|(_, c)| !word_char(*c))
        .map(|(i, _)| start + i).unwrap_or(document.text.len());
    if prefix.is_empty() { return Value::Null; }
    let word = &document.text[start..end];
    if let Some((_, description)) = keyword_items().into_iter().find(|(keyword, _)| *keyword == word) {
        return json!({"contents":{"kind":"markdown","value":format!("**{}**\n\n{}", word, description)}});
    }
    if matches!(word, "print" | "println" | "چاپ") {
        return json!({"contents":{"kind":"markdown","value":"**Built-in output function**\n\nWrites a value to standard output."}});
    }
    Value::Null
}

fn signature_help(document: &Document, params: &Value) -> Value {
    let position = &params["position"];
    let line = position["line"].as_u64().unwrap_or(0) as usize;
    let character = position["character"].as_u64().unwrap_or(0) as usize;
    let offset = position_to_offset(&document.text, line, character);
    let before = &document.text[..offset.min(document.text.len())];
    let Some(open) = before.rfind('(') else { return Value::Null; };
    let head = before[..open].trim_end();
    let name_start = head.char_indices().rev().find(|(_, c)| !word_char(*c))
        .map(|(i, c)| i + c.len_utf8()).unwrap_or(0);
    let name = &head[name_start..];
    if name.is_empty() { return Value::Null; }
    let active_parameter = before[open + 1..].chars().filter(|c| *c == ',').count();
    let mut signatures = Vec::new();
    for line_text in document.text.lines() {
        if let Some(pos) = line_text.find(name) {
            let after = &line_text[pos + name.len()..];
            let after = after.trim_start();
            if let Some(rest) = after.strip_prefix('(') {
                if let Some(close) = rest.find(')') {
                    let parameters = &rest[..close];
                    let label = format!("{}({})", name, parameters);
                    let labels: Vec<Value> = parameters.split(',')
                        .map(str::trim).filter(|p| !p.is_empty())
                        .map(|p| json!({"label":p})).collect();
                    signatures.push(json!({"label":label,"parameters":labels}));
                }
            }
        }
    }
    if signatures.is_empty() { return Value::Null; }
    json!({"signatures":signatures,"activeSignature":0,
        "activeParameter":active_parameter.min(signatures[0]["parameters"].as_array().map(Vec::len).unwrap_or(0).saturating_sub(1))})
}


fn line_character(text: &str, line_index: usize, scalar_column: usize) -> usize {
    text.lines().nth(line_index).unwrap_or("")
        .chars().take(scalar_column).collect::<String>().encode_utf16().count()
}

fn token_range(token: &crate::lexer::Token, text: &str) -> Value {
    let line = token.line.saturating_sub(1);
    let start = line_character(text, line, token.column.saturating_sub(1));
    let end = start + token.lexeme.encode_utf16().count();
    json!({"start":{"line":line,"character":start},
           "end":{"line":line,"character":end}})
}

fn token_at(document: &Document, params: &Value) -> Option<crate::lexer::Token> {
    let line = params["position"]["line"].as_u64().unwrap_or(0) as usize;
    let character = params["position"]["character"].as_u64().unwrap_or(0) as usize;
    crate::lexer::lex(&document.text).ok()?.into_iter().find(|token| {
        if token.line.saturating_sub(1) != line { return false; }
        let start = line_character(&document.text, line, token.column.saturating_sub(1));
        let end = start + token.lexeme.encode_utf16().count();
        character >= start && character <= end
    })
}

fn declaration_token(tokens: &[crate::lexer::Token], name: &str) -> Option<crate::lexer::Token> {
    for (index, token) in tokens.iter().enumerate() {
        if token.kind != crate::lexer::TokenKind::Identifier || token.lexeme != name { continue; }
        let previous = index.checked_sub(1).and_then(|i| tokens.get(i));
        let next = tokens.get(index + 1);
        let before_previous = index.checked_sub(2).and_then(|i| tokens.get(i));
        let is_type_name = previous.is_some_and(|t| matches!(t.kind, crate::lexer::TokenKind::Keyword("class" | "struct" | "interface")));
        let is_function = previous.is_some_and(|t| matches!(t.kind, crate::lexer::TokenKind::Identifier | crate::lexer::TokenKind::Keyword("void" | "int" | "float" | "double" | "string" | "char" | "bool")))
            && next.is_some_and(|t| t.lexeme == "(");
        let is_variable = previous.is_some_and(|t| matches!(t.kind, crate::lexer::TokenKind::Identifier | crate::lexer::TokenKind::Keyword("int" | "float" | "double" | "string" | "char" | "bool" | "var")))
            && next.is_some_and(|t| matches!(t.lexeme.as_str(), "=" | ";" | "," | "[")) ;
        let is_parameter = previous.is_some_and(|t| matches!(t.kind, crate::lexer::TokenKind::Identifier | crate::lexer::TokenKind::Keyword("int" | "float" | "double" | "string" | "char" | "bool")))
            && (before_previous.is_some_and(|t| matches!(t.lexeme.as_str(), "(" | ",")));
        if is_type_name || is_function || is_variable || is_parameter {
            return Some(token.clone());
        }
    }
    None
}

fn semantic_tokens(document: &Document) -> Value {
    let tokens = crate::lexer::lex(&document.text).unwrap_or_default();
    let mut encoded: Vec<(usize, usize, usize, usize, usize)> = Vec::new();
    for token in tokens {
        let kind = match token.kind {
            crate::lexer::TokenKind::Keyword(_) => 0,
            crate::lexer::TokenKind::Identifier => 1,
            crate::lexer::TokenKind::Number => 5,
            crate::lexer::TokenKind::StringLiteral | crate::lexer::TokenKind::CharacterLiteral => 6,
            crate::lexer::TokenKind::Symbol => continue,
        };
        let line = token.line.saturating_sub(1);
        let start = line_character(&document.text, line, token.column.saturating_sub(1));
        let length = token.lexeme.encode_utf16().count();
        if length > 0 { encoded.push((line, start, length, kind, 0)); }
    }
    encoded.sort_by_key(|item| (item.0, item.1));
    let mut data = Vec::with_capacity(encoded.len() * 5);
    let (mut previous_line, mut previous_start) = (0usize, 0usize);
    for (line, start, length, kind, modifiers) in encoded {
        let delta_line = line - previous_line;
        let delta_start = if delta_line == 0 { start - previous_start } else { start };
        data.extend([delta_line as u32, delta_start as u32, length as u32, kind as u32, modifiers as u32]);
        previous_line = line;
        previous_start = start;
    }
    json!({"data":data})
}

fn document_symbols(document: &Document) -> Value {
    let tokens = crate::lexer::lex(&document.text).unwrap_or_default();
    let mut symbols = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind != crate::lexer::TokenKind::Identifier { continue; }
        let previous = index.checked_sub(1).and_then(|i| tokens.get(i));
        let next = tokens.get(index + 1);
        let kind = if previous.is_some_and(|t| matches!(t.kind, crate::lexer::TokenKind::Keyword("class" | "struct" | "interface"))) {
            Some(5)
        } else if next.is_some_and(|t| t.lexeme == "(") && previous.is_some_and(|t| matches!(t.kind, crate::lexer::TokenKind::Identifier | crate::lexer::TokenKind::Keyword(_))) {
            Some(12)
        } else if previous.is_some_and(|t| matches!(t.kind, crate::lexer::TokenKind::Identifier | crate::lexer::TokenKind::Keyword(_)))
            && next.is_some_and(|t| matches!(t.lexeme.as_str(), "=" | ";" | ",")) {
            Some(13)
        } else { None };
        if let Some(kind) = kind {
            let range = token_range(token, &document.text);
            symbols.push(json!({"name":token.lexeme,"kind":kind,"range":range,"selectionRange":range}));
        }
    }
    Value::Array(symbols)
}


fn document_highlights(document: &Document, params: &Value) -> Value {
    let Some(selected) = token_at(document, params) else { return json!([]); };
    if selected.kind != crate::lexer::TokenKind::Identifier { return json!([]); }
    let highlights: Vec<Value> = crate::lexer::lex(&document.text).unwrap_or_default().into_iter()
        .filter(|token| token.kind == crate::lexer::TokenKind::Identifier && token.lexeme == selected.lexeme)
        .map(|token| json!({"range":token_range(&token,&document.text),"kind":1}))
        .collect();
    json!(highlights)
}

fn folding_ranges(document: &Document) -> Value {
    let mut stack: Vec<usize> = Vec::new();
    let mut ranges = Vec::new();
    for token in crate::lexer::lex(&document.text).unwrap_or_default() {
        if token.lexeme == "{" {
            stack.push(token.line.saturating_sub(1));
        } else if token.lexeme == "}" {
            if let Some(start_line) = stack.pop() {
                let end_line = token.line.saturating_sub(1);
                if end_line > start_line {
                    ranges.push(json!({"startLine":start_line,"endLine":end_line,"kind":"region"}));
                }
            }
        }
    }
    json!(ranges)
}

fn send(value: &Value) -> io::Result<()> {
    let body = serde_json::to_vec(value).map_err(io::Error::other)?;
    let stdout = io::stdout();
    let mut out = stdout.lock();
    write!(out, "Content-Length: {}\r\n\r\n", body.len())?;
    out.write_all(&body)?;
    out.flush()
}


fn apply_content_changes(text: &mut String, changes: &[Value]) {
    for change in changes {
        let Some(replacement) = change["text"].as_str() else { continue; };
        let Some(range) = change.get("range") else {
            *text = replacement.to_string();
            continue;
        };
        let start = position_to_offset(
            text,
            range["start"]["line"].as_u64().unwrap_or(0) as usize,
            range["start"]["character"].as_u64().unwrap_or(0) as usize,
        );
        let end = position_to_offset(
            text,
            range["end"]["line"].as_u64().unwrap_or(0) as usize,
            range["end"]["character"].as_u64().unwrap_or(0) as usize,
        );
        if start <= end && end <= text.len() && text.is_char_boundary(start) && text.is_char_boundary(end) {
            text.replace_range(start..end, replacement);
        }
    }
}

fn handle(message: Value, documents: &mut HashMap<String, Document>) -> (Option<Value>, Vec<Value>, bool) {
    let method = message["method"].as_str().unwrap_or("");
    let id = message.get("id").cloned();
    let params = &message["params"];
    let mut notifications = Vec::new();
    let shutdown = false;

    match method {
        "initialize" => {
            let result = json!({
                "capabilities": {
                    "textDocumentSync": {"openClose":true,"change":2},
                    "completionProvider": {"resolveProvider":false,"triggerCharacters":[".",":"]},
                    "hoverProvider": true,
                    "signatureHelpProvider": {"triggerCharacters":["(",","]},
                    "definitionProvider": true,
                    "referencesProvider": true,
                    "renameProvider": {"prepareProvider":true},
                    "documentSymbolProvider": true,
                    "documentHighlightProvider": true,
                    "foldingRangeProvider": true,
                    "semanticTokensProvider": {
                        "legend": {"tokenTypes":["keyword","variable","class","function","property","number","string"],"tokenModifiers":[]},
                        "full": true
                    },
                },
                "serverInfo":{"name":"Raphoc Language Server","version":"0.1.0"}
            });
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "initialized" | "$/setTrace" => {}
        "shutdown" => {
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":Value::Null})), notifications, false);
        }
        "exit" => return (None, notifications, true),
        "textDocument/didOpen" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("").to_string();
            let document = Document {
                text: params["textDocument"]["text"].as_str().unwrap_or("").to_string(),
                version: params["textDocument"]["version"].as_i64().unwrap_or(0),
            };
            notifications.push(publish_diagnostics(&uri, &document));
            documents.insert(uri, document);
        }
        "textDocument/didChange" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("").to_string();
            if let Some(document) = documents.get_mut(&uri) {
                if let Some(changes) = params["contentChanges"].as_array() {
                    apply_content_changes(&mut document.text, changes);
                    document.version = params["textDocument"]["version"].as_i64().unwrap_or(document.version);
                    notifications.push(publish_diagnostics(&uri, document));
                }
            }
        }
        "textDocument/didClose" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("").to_string();
            documents.remove(&uri);
            notifications.push(json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":[]}}));
        }
        "textDocument/completion" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let result = documents.get(uri).map(|d| completion(d, params)).unwrap_or(json!({"items":[]}));
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "textDocument/hover" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let result = documents.get(uri).map(|d| hover(d, params)).unwrap_or(Value::Null);
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "textDocument/semanticTokens/full" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let result = documents.get(uri).map(semantic_tokens).unwrap_or(json!({"data":[]})); 
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "textDocument/documentHighlight" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let result = documents.get(uri).map(|d| document_highlights(d, params)).unwrap_or(json!([]));
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "textDocument/foldingRange" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let result = documents.get(uri).map(folding_ranges).unwrap_or(json!([]));
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "textDocument/documentSymbol" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let result = documents.get(uri).map(document_symbols).unwrap_or(json!([]));
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "textDocument/definition" | "textDocument/references" | "textDocument/prepareRename" | "textDocument/rename" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let Some(document) = documents.get(uri) else {
                return (Some(json!({"jsonrpc":"2.0","id":id,"result":Value::Null})), notifications, false);
            };
            let Some(selected) = token_at(document, params) else {
                return (Some(json!({"jsonrpc":"2.0","id":id,"result":Value::Null})), notifications, false);
            };
            if selected.kind != crate::lexer::TokenKind::Identifier {
                return (Some(json!({"jsonrpc":"2.0","id":id,"result":Value::Null})), notifications, false);
            }
            let tokens = crate::lexer::lex(&document.text).unwrap_or_default();
            let declaration = declaration_token(&tokens, &selected.lexeme);
            let result = match method {
                "textDocument/definition" => declaration.map(|token| json!({
                    "uri":uri,"range":token_range(&token,&document.text)
                })).unwrap_or(Value::Null),
                "textDocument/references" => {
                    let include_declaration = params["context"]["includeDeclaration"].as_bool().unwrap_or(true);
                    let locations: Vec<Value> = tokens.iter()
                        .filter(|token| token.kind == crate::lexer::TokenKind::Identifier && token.lexeme == selected.lexeme)
                        .filter(|token| include_declaration || declaration.as_ref().is_none_or(|decl| decl.line != token.line || decl.column != token.column))
                        .map(|token| json!({"uri":uri,"range":token_range(token,&document.text)})).collect();
                    json!(locations)
                }
                "textDocument/prepareRename" => {
                    json!({"range":token_range(&selected,&document.text),"placeholder":selected.lexeme})
                }
                _ => {
                    let new_name = params["newName"].as_str().unwrap_or("");
                    if new_name.is_empty() || !new_name.chars().next().is_some_and(|c| c == '_' || c.is_alphabetic())
                        || !new_name.chars().all(|c| c == '_' || c.is_alphanumeric() || c == '\u{200c}') {
                        return (Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":-32602,"message":"Invalid identifier"}})), notifications, false);
                    }
                    let edits: Vec<Value> = tokens.iter()
                        .filter(|token| token.kind == crate::lexer::TokenKind::Identifier && token.lexeme == selected.lexeme)
                        .map(|token| json!({"range":token_range(token,&document.text),"newText":new_name})).collect();
                    json!({"changes":{uri:edits}})
                }
            };
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "textDocument/signatureHelp" => {
            let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
            let result = documents.get(uri).map(|d| signature_help(d, params)).unwrap_or(Value::Null);
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        _ => {
            if id.is_some() {
                return (Some(json!({"jsonrpc":"2.0","id":id,"result":Value::Null})), notifications, false);
            }
        }
    }
    (None, notifications, shutdown)
}

pub fn run() {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut documents: HashMap<String, Document> = HashMap::new();
    loop {
        let mut content_length = None;
        let mut line = String::new();
        loop {
            line.clear();
            match input.read_line(&mut line) {
                Ok(0) => return,
                Ok(_) => {},
                Err(_) => return,
            }
            if line == "\r\n" || line == "\n" { break; }
            if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                content_length = value.trim().parse::<usize>().ok();
            }
        }
        let Some(length) = content_length else { continue; };
        if length > 16 * 1024 * 1024 { return; }
        let mut body = vec![0; length];
        if input.read_exact(&mut body).is_err() { return; }
        let Ok(message) = serde_json::from_slice::<Value>(&body) else { continue; };
        let (response, notifications, should_exit) = handle(message, &mut documents);
        for notification in notifications { if send(&notification).is_err() { return; } }
        if let Some(response) = response { if send(&response).is_err() { return; } }
        if should_exit { return; }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_completion_offers_fields_properties_and_methods() {
        let document = Document {
            text: "class Player { int health; string name { get; set; } void Move(int amount) {} void Test() { Player player; player.he } }".into(),
            version: 1,
        };
        let result = completion(&document, &json!({"position":{"line":0,"character":116}}));
        let labels: Vec<&str> = result["items"].as_array().unwrap().iter()
            .filter_map(|item| item["label"].as_str()).collect();
        assert!(labels.contains(&"health"));
    }

    #[test]
    fn document_highlights_all_same_named_identifiers() {
        let document = Document { text: "int count; count = count + 1;".into(), version: 1 };
        let result = document_highlights(&document, &json!({"position":{"line":0,"character":5}}));
        assert_eq!(result.as_array().unwrap().len(), 3);
    }

    #[test]
    fn folding_ranges_pair_multiline_braces() {
        let document = Document { text: "class A {\n void B() {\n }\n}".into(), version: 1 };
        let result = folding_ranges(&document);
        assert_eq!(result.as_array().unwrap().len(), 2);
    }

    #[test]
    fn incremental_changes_apply_utf16_ranges_in_order() {
        let mut text = "سلام player".to_string();
        apply_content_changes(&mut text, &[
            json!({"range":{"start":{"line":0,"character":5},"end":{"line":0,"character":11}},"text":"بازیکن"}),
            json!({"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":4}},"text":"درود"}),
        ]);
        assert_eq!(text, "درود بازیکن");
    }

    #[test]
    fn full_document_change_replaces_existing_text() {
        let mut text = "old".to_string();
        apply_content_changes(&mut text, &[json!({"text":"new"})]);
        assert_eq!(text, "new");
    }

    #[test]
    fn semantic_tokens_encode_utf16_lengths_for_persian_identifiers() {
        let document = Document { text: "عدد شمار = ۱۲;".into(), version: 1 };
        let result = semantic_tokens(&document);
        let data = result["data"].as_array().unwrap();
        assert!(!data.is_empty());
        assert_eq!(data.len() % 5, 0);
    }

    #[test]
    fn declaration_lookup_finds_function_and_class_names() {
        let tokens = crate::lexer::lex("class Player {} int score() { return 1; }").unwrap();
        assert!(declaration_token(&tokens, "Player").is_some());
        assert!(declaration_token(&tokens, "score").is_some());
    }

    #[test]
    fn document_symbols_expose_type_and_function_declarations() {
        let document = Document { text: "class Player {} int score() { return 1; }".into(), version: 1 };
        let symbols = document_symbols(&document);
        assert!(symbols.as_array().unwrap().iter().any(|item| item["name"] == "Player"));
        assert!(symbols.as_array().unwrap().iter().any(|item| item["name"] == "score"));
    }

    #[test]
    fn completion_offers_bilingual_keywords_and_replaces_the_prefix() {
        let document = Document { text: "void main() { pri }".into(), version: 1 };
        let result = completion(&document, &json!({
            "position":{"line":0,"character":16}
        }));
        let items = result["items"].as_array().unwrap();
        let print = items.iter().find(|item| item["label"] == "print").unwrap();
        assert_eq!(print["textEdit"]["newText"], "print");
        assert!(items.iter().any(|item| item["label"] == "private"));
    }

    #[test]
    fn completion_supports_persian_keyword_prefixes() {
        let document = Document { text: "ته".into(), version: 1 };
        let result = completion(&document, &json!({
            "position":{"line":0,"character":2}
        }));
        assert!(result["items"].as_array().unwrap().iter().any(|item| item["label"] == "تهی"));
    }

    #[test]
    fn lsp_positions_count_utf16_code_units() {
        let text = "a🙂b";
        assert_eq!(position_to_offset(text, 0, 3), 5);
        assert_eq!(offset_to_position(text, 5), (0, 3));
    }

    #[test]
    fn signature_help_finds_parameter_list_and_active_argument() {
        let document = Document {
            text: "int sum(int left, int right) { return left + right; }\nvoid main() { sum(1, ".into(),
            version: 1,
        };
        let result = signature_help(&document, &json!({"position":{"line":1,"character":24}}));
        assert_eq!(result["signatures"][0]["label"], "sum(int left, int right)");
        assert_eq!(result["activeParameter"], 1);
    }
}
