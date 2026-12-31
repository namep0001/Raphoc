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
    let mut items = Vec::new();

    for (word, detail) in keyword_items() {
        if prefix.is_empty() || word.starts_with(&prefix) || word.to_lowercase().starts_with(&prefix.to_lowercase()) {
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

    if let Ok(tokens) = crate::lexer::lex(&document.text) {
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
    }
    for (word, detail) in [("print", "Write a value to standard output"), ("چاپ", "نوشتن مقدار در خروجی")] {
        if prefix.is_empty() || word.starts_with(&prefix) {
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

fn send(value: &Value) -> io::Result<()> {
    let body = serde_json::to_vec(value).map_err(io::Error::other)?;
    let stdout = io::stdout();
    let mut out = stdout.lock();
    write!(out, "Content-Length: {}\r\n\r\n", body.len())?;
    out.write_all(&body)?;
    out.flush()
}

fn handle(message: Value, documents: &mut HashMap<String, Document>) -> (Option<Value>, Vec<Value>, bool) {
    let method = message["method"].as_str().unwrap_or("");
    let id = message.get("id").cloned();
    let params = &message["params"];
    let mut notifications = Vec::new();
    let mut shutdown = false;

    match method {
        "initialize" => {
            let result = json!({
                "capabilities": {
                    "textDocumentSync": 1,
                    "completionProvider": {"resolveProvider":false,"triggerCharacters":[".",":"]},
                    "hoverProvider": true,
                    "signatureHelpProvider": {"triggerCharacters":["(",","]},
                },
                "serverInfo":{"name":"Raphoc Language Server","version":"0.1.0"}
            });
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":result})), notifications, false);
        }
        "initialized" | "$/setTrace" => {}
        "shutdown" => {
            shutdown = true;
            return (Some(json!({"jsonrpc":"2.0","id":id,"result":Value::Null})), notifications, shutdown);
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
                if let Some(change) = params["contentChanges"].as_array().and_then(|a| a.last()) {
                    document.text = change["text"].as_str().unwrap_or("").to_string();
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
