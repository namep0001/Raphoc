use std::collections::{HashMap, HashSet};
use crate::parser::{Expr, Function, Item, Program, Statement};

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(HashMap<String, Json>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self { Json::Object(values) => values.get(key), _ => None }
    }
    fn string(&self) -> Option<&str> {
        match self { Json::String(value) => Some(value), _ => None }
    }
    fn array(&self) -> Option<&[Json]> {
        match self { Json::Array(values) => Some(values), _ => None }
    }
    fn number_text(&self) -> Option<&str> {
        match self { Json::Number(value) => Some(value), _ => None }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphError {
    pub message: String,
}

impl GraphError {
    fn new(message: impl Into<String>) -> Self { Self { message: message.into() } }
}

struct JsonParser {
    chars: Vec<char>,
    cursor: usize,
}

impl JsonParser {
    fn new(source: &str) -> Self { Self { chars: source.chars().collect(), cursor: 0 } }
    fn peek(&self) -> Option<char> { self.chars.get(self.cursor).copied() }
    fn take(&mut self) -> Option<char> {
        let value = self.peek()?;
        self.cursor += 1;
        Some(value)
    }
    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(' ' | '\n' | '\r' | '\t')) { self.cursor += 1; }
    }
    fn expect(&mut self, expected: char) -> Result<(), GraphError> {
        if self.take() == Some(expected) { Ok(()) }
        else { Err(GraphError::new(format!("Expected '{expected}' in graph JSON at character {}", self.cursor + 1))) }
    }
    fn parse(mut self) -> Result<Json, GraphError> {
        let value = self.value()?;
        self.whitespace();
        if self.peek().is_some() { return Err(GraphError::new("Unexpected trailing content after graph JSON")); }
        Ok(value)
    }
    fn value(&mut self) -> Result<Json, GraphError> {
        self.whitespace();
        match self.peek() {
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('"') => self.string().map(Json::String),
            Some('t') => { self.keyword("true")?; Ok(Json::Bool(true)) }
            Some('f') => { self.keyword("false")?; Ok(Json::Bool(false)) }
            Some('n') => { self.keyword("null")?; Ok(Json::Null) }
            Some('-' | '0'..='9') => self.number().map(Json::Number),
            _ => Err(GraphError::new(format!("Invalid graph JSON value at character {}", self.cursor + 1))),
        }
    }
    fn keyword(&mut self, expected: &str) -> Result<(), GraphError> {
        for character in expected.chars() {
            if self.take() != Some(character) {
                return Err(GraphError::new(format!("Invalid JSON keyword at character {}", self.cursor + 1)));
            }
        }
        Ok(())
    }
    fn object(&mut self) -> Result<Json, GraphError> {
        self.expect('{')?;
        let mut values = HashMap::new();
        self.whitespace();
        if self.peek() == Some('}') { self.take(); return Ok(Json::Object(values)); }
        loop {
            self.whitespace();
            if self.peek() != Some('"') { return Err(GraphError::new("Graph JSON object keys must be strings")); }
            let key = self.string()?;
            self.whitespace();
            self.expect(':')?;
            let value = self.value()?;
            if values.insert(key.clone(), value).is_some() {
                return Err(GraphError::new(format!("Duplicate JSON property '{key}'")));
            }
            self.whitespace();
            match self.take() {
                Some(',') => continue,
                Some('}') => break,
                _ => return Err(GraphError::new("Expected ',' or '}' in graph JSON object")),
            }
        }
        Ok(Json::Object(values))
    }
    fn array(&mut self) -> Result<Json, GraphError> {
        self.expect('[')?;
        let mut values = Vec::new();
        self.whitespace();
        if self.peek() == Some(']') { self.take(); return Ok(Json::Array(values)); }
        loop {
            values.push(self.value()?);
            self.whitespace();
            match self.take() {
                Some(',') => continue,
                Some(']') => break,
                _ => return Err(GraphError::new("Expected ',' or ']' in graph JSON array")),
            }
        }
        Ok(Json::Array(values))
    }
    fn string(&mut self) -> Result<String, GraphError> {
        self.expect('"')?;
        let mut result = String::new();
        loop {
            match self.take() {
                Some('"') => return Ok(result),
                Some('\\') => match self.take() {
                    Some('"') => result.push('"'),
                    Some('\\') => result.push('\\'),
                    Some('/') => result.push('/'),
                    Some('b') => result.push('\u{0008}'),
                    Some('f') => result.push('\u{000C}'),
                    Some('n') => result.push('\n'),
                    Some('r') => result.push('\r'),
                    Some('t') => result.push('\t'),
                    Some('u') => {
                        let first = self.hex_quad()?;
                        let scalar = if (0xD800..=0xDBFF).contains(&first) {
                            if self.take() != Some('\\') || self.take() != Some('u') {
                                return Err(GraphError::new("High surrogate in JSON string is missing its low surrogate"));
                            }
                            let second = self.hex_quad()?;
                            if !(0xDC00..=0xDFFF).contains(&second) {
                                return Err(GraphError::new("Invalid low surrogate in JSON string"));
                            }
                            0x10000 + (((first - 0xD800) as u32) << 10) + (second - 0xDC00) as u32
                        } else if (0xDC00..=0xDFFF).contains(&first) {
                            return Err(GraphError::new("Unexpected low surrogate in JSON string"));
                        } else { first as u32 };
                        result.push(char::from_u32(scalar).ok_or_else(|| GraphError::new("Invalid Unicode scalar in JSON string"))?);
                    }
                    _ => return Err(GraphError::new("Invalid escape sequence in graph JSON string")),
                },
                Some(character) if character >= ' ' => result.push(character),
                Some(_) => return Err(GraphError::new("Unescaped control character in graph JSON string")),
                None => return Err(GraphError::new("Unterminated graph JSON string")),
            }
        }
    }
    fn hex_quad(&mut self) -> Result<u16, GraphError> {
        let mut value = 0u16;
        for _ in 0..4 {
            let digit = self.take().and_then(|c| c.to_digit(16))
                .ok_or_else(|| GraphError::new("Invalid Unicode escape in graph JSON"))?;
            value = (value << 4) | digit as u16;
        }
        Ok(value)
    }
    fn number(&mut self) -> Result<String, GraphError> {
        let start = self.cursor;
        if self.peek() == Some('-') { self.take(); }
        match self.peek() {
            Some('0') => { self.take(); }
            Some('1'..='9') => {
                self.take();
                while self.peek().is_some_and(|c| c.is_ascii_digit()) { self.take(); }
            }
            _ => return Err(GraphError::new("Invalid number in graph JSON")),
        }
        if self.peek() == Some('.') {
            self.take();
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) { return Err(GraphError::new("Invalid fraction in graph JSON")); }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) { self.take(); }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.take();
            if matches!(self.peek(), Some('+' | '-')) { self.take(); }
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) { return Err(GraphError::new("Invalid exponent in graph JSON")); }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) { self.take(); }
        }
        Ok(self.chars[start..self.cursor].iter().collect())
    }
}

#[derive(Debug, Clone)]
struct Node {
    id: String,
    kind: String,
    symbol: String,
    data: Json,
}

#[derive(Debug, Clone)]
struct Connection {
    from_node: String,
    from_pin: String,
    to_node: String,
    to_pin: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction { Input, Output }

#[derive(Debug, Clone)]
struct Pin {
    direction: Direction,
    kind: String,
}

struct Graph {
    name: String,
    nodes: Vec<Node>,
    by_id: HashMap<String, usize>,
    connections: Vec<Connection>,
    variables: Vec<(String, String, String)>,
    imports: Vec<String>,
    incoming: HashMap<(String, String), usize>,
    outgoing: HashMap<(String, String), usize>,
}

fn required_string<'a>(value: &'a Json, key: &str, context: &str) -> Result<&'a str, GraphError> {
    value.get(key).and_then(Json::string)
        .ok_or_else(|| GraphError::new(format!("{context} requires a string '{key}'")))
}

fn valid_identifier_path(value: &str) -> bool {
    if value.is_empty() { return false; }
    value.split('.').all(|part| {
        let mut chars = part.chars();
        let Some(first) = chars.next() else { return false; };
        (first == '_' || first.is_alphabetic()) &&
            chars.all(|c| c == '_' || c == '\u{200c}' || c.is_alphanumeric())
    })
}

fn quote_source_string(value: &str) -> String {
    let mut result = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            '\0' => result.push_str("\\0"),
            c if c.is_control() => result.push_str(&format!("\\u{{{:X}}}", c as u32)),
            c => result.push(c),
        }
    }
    result.push('"');
    result
}

fn canonical_pin_type(value: &str) -> &str {
    match value.to_ascii_lowercase().as_str() {
        "int" | "integer" | "float" | "double" | "number" | "long" | "short" | "byte" => "number",
        "bool" | "boolean" => "bool",
        "string" | "text" | "char" | "character" => "string",
        "exec" => "exec",
        _ => value,
    }
}

impl Graph {
    fn parse(source: &str) -> Result<Self, GraphError> {
        let root = JsonParser::new(source).parse()?;
        if root.get("formatVersion").and_then(Json::number_text) != Some("1") {
            return Err(GraphError::new("Unsupported graph formatVersion; expected 1"));
        }
        let language = required_string(&root, "sourceLanguage", "Graph document")?;
        if !matches!(language, "en" | "fa" | "mixed") {
            return Err(GraphError::new("sourceLanguage must be 'en', 'fa' or 'mixed'"));
        }
        let name = root.get("name").and_then(Json::string).unwrap_or("Raphoc graph").to_string();
        let mut imports = Vec::new();
        if let Some(metadata) = root.get("metadata") {
            if !matches!(metadata, Json::Object(_)) {
                return Err(GraphError::new("Graph metadata must be an object"));
            }
            if let Some(values) = metadata.get("imports") {
                let values = values.array().ok_or_else(|| GraphError::new("metadata.imports must be an array"))?;
                let mut unique = HashSet::new();
                for value in values {
                    let import = value.string().ok_or_else(|| GraphError::new("Graph imports must be strings"))?;
                    if !valid_identifier_path(import) || !unique.insert(import.to_string()) {
                        return Err(GraphError::new(format!("Graph import '{import}' is invalid or duplicated")));
                    }
                    if !imports.iter().any(|existing| existing == import) { imports.push(import.to_string()); }
                }
            }
        }
        if imports.is_empty() { imports.push("Raphoc.Core".to_string()); }
        let node_values = root.get("nodes").and_then(Json::array)
            .ok_or_else(|| GraphError::new("Graph document requires a 'nodes' array"))?;
        let connection_values = root.get("connections").and_then(Json::array)
            .ok_or_else(|| GraphError::new("Graph document requires a 'connections' array"))?;
        let mut nodes = Vec::new();
        let mut by_id = HashMap::new();
        for value in node_values {
            let id = required_string(value, "id", "Graph node")?.to_string();
            let kind = required_string(value, "kind", &format!("Node '{id}'"))?.to_string();
            let symbol = value.get("symbol").and_then(Json::string).unwrap_or("").to_string();
            if id.is_empty() || by_id.contains_key(&id) {
                return Err(GraphError::new(format!("Node id '{id}' is empty or duplicated")));
            }
            if !matches!(kind.as_str(), "event" | "literal" | "variable.get" | "variable.set" | "operator" | "call" | "branch" | "loop" | "return" | "comment") {
                return Err(GraphError::new(format!("Node '{id}' has unsupported kind '{kind}'")));
            }
            let position = value.get("position").ok_or_else(|| GraphError::new(format!("Node '{id}' has no position")))?;
            for axis in ["x", "y"] {
                let number = position.get(axis).and_then(Json::number_text)
                    .ok_or_else(|| GraphError::new(format!("Node '{id}' position requires numeric '{axis}'")))?;
                if !number.parse::<f64>().is_ok_and(f64::is_finite) {
                    return Err(GraphError::new(format!("Node '{id}' position '{axis}' must be finite")));
                }
            }
            let data = value.get("data").cloned().unwrap_or(Json::Object(HashMap::new()));
            if !matches!(data, Json::Object(_)) {
                return Err(GraphError::new(format!("Node '{id}' data must be an object")));
            }
            if matches!(kind.as_str(), "call" | "variable.get" | "variable.set" | "event") && !valid_identifier_path(&symbol) {
                return Err(GraphError::new(format!("Node '{id}' has an invalid or missing symbol '{symbol}'")));
            }
            if kind == "event" && data.get("functionName").and_then(Json::string).is_some_and(|name| !valid_identifier_path(name) || name.contains('.')) {
                return Err(GraphError::new(format!("Event node '{id}' has an invalid functionName")));
            }
            if kind == "call" {
                let types = data.get("parameterTypes").and_then(Json::array).unwrap_or(&[]);
                let names = data.get("parameterNames").and_then(Json::array).unwrap_or(&[]);
                if types.len() != names.len() ||
                    types.iter().any(|value| value.string().is_none_or(|ty| !valid_type(ty) || ty == "void")) ||
                    names.iter().any(|value| value.string().is_none_or(|name| !valid_identifier_path(name) || name.contains('.') || matches!(name, "exec" | "next" | "value"))) {
                    return Err(GraphError::new(format!("Call node '{id}' has invalid parameter names or types")));
                }
                let mut unique_names = HashSet::new();
                if names.iter().filter_map(Json::string).any(|name| !unique_names.insert(name)) {
                    return Err(GraphError::new(format!("Call node '{id}' has duplicate parameter names")));
                }
                if data.get("returnType").and_then(Json::string).is_some_and(|ty| !valid_type(ty)) {
                    return Err(GraphError::new(format!("Call node '{id}' has an invalid return type")));
                }
            }
            if kind == "operator" {
                for key in ["inputType", "outputType"] {
                    if data.get(key).and_then(Json::string).is_some_and(|ty| !valid_type(ty)) {
                        return Err(GraphError::new(format!("Operator node '{id}' has an invalid {key}")));
                    }
                }
            }
            if kind == "literal" {
                let ty = data.get("valueType").and_then(Json::string).unwrap_or("number");
                if !matches!(ty, "number" | "bool" | "string") {
                    return Err(GraphError::new(format!("Literal node '{id}' has unsupported value type '{ty}'")));
                }
                if data.get("numericType").and_then(Json::string).is_some_and(|numeric_type|
                    ty != "number" || !matches!(numeric_type, "int" | "float" | "double" | "number")) {
                    return Err(GraphError::new(format!("Literal node '{id}' has unsupported numericType for valueType '{ty}'")));
                }
                let value = data.get("value").cloned().unwrap_or_else(|| default_value(ty));
                literal_source(&value, data.get("numericType").and_then(Json::string).unwrap_or(ty))?;
            }
            if matches!(kind.as_str(), "variable.get" | "variable.set") &&
                data.get("type").and_then(Json::string).is_some_and(|ty| !valid_type(ty)) {
                return Err(GraphError::new(format!("Variable node '{id}' has an invalid type")));
            }
            by_id.insert(id.clone(), nodes.len());
            nodes.push(Node { id, kind, symbol, data });
        }
        let mut connections = Vec::new();
        let mut incoming = HashMap::new();
        let mut outgoing = HashMap::new();
        for value in connection_values {
            let connection = Connection {
                from_node: required_string(value, "fromNode", "Connection")?.to_string(),
                from_pin: required_string(value, "fromPin", "Connection")?.to_string(),
                to_node: required_string(value, "toNode", "Connection")?.to_string(),
                to_pin: required_string(value, "toPin", "Connection")?.to_string(),
            };
            let source_index = *by_id.get(&connection.from_node)
                .ok_or_else(|| GraphError::new(format!("Connection references missing source node '{}'", connection.from_node)))?;
            let target_index = *by_id.get(&connection.to_node)
                .ok_or_else(|| GraphError::new(format!("Connection references missing target node '{}'", connection.to_node)))?;
            let source_pin = node_pin(&nodes[source_index], &connection.from_pin)
                .filter(|pin| pin.direction == Direction::Output)
                .ok_or_else(|| GraphError::new(format!("Node '{}' has no output pin '{}'", connection.from_node, connection.from_pin)))?;
            let target_pin = node_pin(&nodes[target_index], &connection.to_pin)
                .filter(|pin| pin.direction == Direction::Input)
                .ok_or_else(|| GraphError::new(format!("Node '{}' has no input pin '{}'", connection.to_node, connection.to_pin)))?;
            if source_pin.kind != target_pin.kind && source_pin.kind != "any" && target_pin.kind != "any" {
                return Err(GraphError::new(format!("Connection {}.{} -> {}.{} has incompatible types '{}' and '{}'",
                    connection.from_node, connection.from_pin, connection.to_node, connection.to_pin, source_pin.kind, target_pin.kind)));
            }
            let input_key = (connection.to_node.clone(), connection.to_pin.clone());
            if incoming.insert(input_key, connections.len()).is_some() {
                return Err(GraphError::new(format!("Input pin '{}.{}' has more than one connection", connection.to_node, connection.to_pin)));
            }
            let output_key = (connection.from_node.clone(), connection.from_pin.clone());
            if outgoing.insert(output_key, connections.len()).is_some() {
                // Execution outputs are single-successor edges. Data outputs may fan out.
                if source_pin.kind == "exec" {
                    return Err(GraphError::new(format!("Execution output '{}.{}' has more than one connection", connection.from_node, connection.from_pin)));
                }
            }
            connections.push(connection);
        }
        let mut variables = Vec::new();
        if let Some(values) = root.get("variables") {
            let values = values.array().ok_or_else(|| GraphError::new("'variables' must be an array"))?;
            let mut names = HashSet::new();
            for value in values {
                let name = required_string(value, "name", "Graph variable")?.to_string();
                let ty = required_string(value, "type", &format!("Variable '{name}'"))?.to_string();
                if !valid_identifier_path(&name) || name.contains('.') || !valid_type(&ty) {
                    return Err(GraphError::new(format!("Graph variable '{name}' has an invalid name or type '{ty}'")));
                }
                if !names.insert(name.clone()) { return Err(GraphError::new(format!("Graph variable '{name}' is duplicated"))); }
                let default = value.get("default").cloned().unwrap_or_else(|| default_value(&ty));
                let default_source = literal_source(&default, &ty)?;
                variables.push((name, ty, default_source));
            }
        }
        for node in nodes.iter().filter(|node| matches!(node.kind.as_str(), "variable.get" | "variable.set")) {
            let declared_type = node.data.get("type").and_then(Json::string);
            if let Some((_, existing_type, _)) = variables.iter().find(|(name, _, _)| name == &node.symbol) {
                if declared_type.is_some_and(|ty| ty != existing_type) {
                    return Err(GraphError::new(format!(
                        "Variable node '{}' declares type '{}' but graph variable '{}' uses '{}'",
                        node.id, declared_type.unwrap(), node.symbol, existing_type
                    )));
                }
            } else {
                let ty = declared_type.unwrap_or("number");
                if !valid_type(ty) {
                    return Err(GraphError::new(format!("Variable node '{}' has invalid type '{ty}'", node.id)));
                }
                let default = literal_source(&default_value(ty), ty)?;
                variables.push((node.symbol.clone(), ty.to_string(), default));
            }
        }
        Ok(Self { name, nodes, by_id, connections, variables, imports, incoming, outgoing })
    }

    fn connection_from(&self, node: &str, pin: &str) -> Option<&Connection> {
        self.outgoing.get(&(node.to_string(), pin.to_string())).map(|index| &self.connections[*index])
    }
    fn connection_to(&self, node: &str, pin: &str) -> Option<&Connection> {
        self.incoming.get(&(node.to_string(), pin.to_string())).map(|index| &self.connections[*index])
    }
    fn node(&self, id: &str) -> &Node { &self.nodes[self.by_id[id]] }

    fn expression(
        &self,
        node_id: &str,
        pin_id: &str,
        active: &mut HashSet<String>,
        prelude: &mut Vec<String>,
        temporary_index: &mut usize,
        call_values: &mut HashMap<String, String>,
    ) -> Result<String, GraphError> {
        let connection = self.connection_to(node_id, pin_id)
            .ok_or_else(|| GraphError::new(format!("Required value input '{}.{}' is not connected", node_id, pin_id)))?;
        self.expression_node(&connection.from_node, &connection.from_pin, active, prelude, temporary_index, call_values)
    }

    fn expression_node(
        &self,
        node_id: &str,
        output_pin: &str,
        active: &mut HashSet<String>,
        prelude: &mut Vec<String>,
        temporary_index: &mut usize,
        call_values: &mut HashMap<String, String>,
    ) -> Result<String, GraphError> {
        if !active.insert(node_id.to_string()) {
            return Err(GraphError::new(format!("Data dependency cycle detected at node '{node_id}'")));
        }
        let node = self.node(node_id);
        let expression = match node.kind.as_str() {
            "literal" if output_pin == "value" => {
                let ty = node.data.get("valueType").and_then(Json::string).unwrap_or("number");
                let numeric_type = node.data.get("numericType").and_then(Json::string).unwrap_or(ty);
                let value = node.data.get("value").cloned().unwrap_or_else(|| default_value(ty));
                literal_source(&value, numeric_type)?
            }
            "variable.get" if output_pin == "value" => node.symbol.clone(),
            "operator" if output_pin == "value" => {
                let left = self.expression(node_id, "left", active, prelude, temporary_index, call_values)?;
                let right = self.expression(node_id, "right", active, prelude, temporary_index, call_values)?;
                let operator = node.data.get("operator").and_then(Json::string).unwrap_or(&node.symbol);
                let operator = match operator {
                    "add" => "+", "subtract" => "-", "multiply" => "*", "divide" => "/", "modulo" => "%",
                    other => other,
                };
                if !matches!(operator, "+" | "-" | "*" | "/" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||") {
                    return Err(GraphError::new(format!("Operator node '{node_id}' uses unsupported operator '{operator}'")));
                }
                format!("({left} {operator} {right})")
            }
            "call" if output_pin == "value" => {
                let return_type = node.data.get("returnType").and_then(Json::string).unwrap_or("void");
                if return_type == "void" {
                    return Err(GraphError::new(format!("Void call node '{}' cannot be used as a value", node.id)));
                }
                if let Some(cached) = call_values.get(node_id) {
                    cached.clone()
                } else {
                    let call = self.call_expression(node, prelude, temporary_index, call_values)?;
                    let temporary = format!("__raphoc_graph_value_{}", *temporary_index);
                    *temporary_index += 1;
                    prelude.push(format!("{return_type} {temporary} = {call};"));
                    call_values.insert(node_id.to_string(), temporary.clone());
                    temporary
                }
            },
            _ => return Err(GraphError::new(format!("Node '{node_id}' of kind '{}' cannot provide value pin '{output_pin}'", node.kind))),
        };
        active.remove(node_id);
        Ok(expression)
    }

    fn call_expression(
        &self,
        node: &Node,
        prelude: &mut Vec<String>,
        temporary_index: &mut usize,
        call_values: &mut HashMap<String, String>,
    ) -> Result<String, GraphError> {
        let return_type = node.data.get("returnType").and_then(Json::string).unwrap_or("void");
        if return_type == "void" {
            return Err(GraphError::new(format!("Void call node '{}' cannot be used as a value", node.id)));
        }
        let parameter_types = node.data.get("parameterTypes").and_then(Json::array).unwrap_or(&[]);
        let parameter_names = node.data.get("parameterNames").and_then(Json::array).unwrap_or(&[]);
        if parameter_names.len() != parameter_types.len() {
            return Err(GraphError::new(format!("Call node '{}' has inconsistent parameter names and types", node.id)));
        }
        let mut arguments = Vec::new();
        for parameter in parameter_names {
            let name = parameter.string().ok_or_else(|| GraphError::new(format!("Call node '{}' has an invalid parameter name", node.id)))?;
            let mut active = HashSet::new();
            arguments.push(self.expression(&node.id, name, &mut active, prelude, temporary_index, call_values)?);
        }
        Ok(format!("{}({})", node.symbol, arguments.join(", ")))
    }

    fn emit_chain(
        &self,
        from_node: &str,
        from_pin: &str,
        active: &mut HashSet<String>,
        emitted: &mut HashSet<String>,
        temporary_index: &mut usize,
        call_values: &mut HashMap<String, String>,
    ) -> Result<String, GraphError> {
        let Some(connection) = self.connection_from(from_node, from_pin) else { return Ok(String::new()); };
        self.emit_node(&connection.to_node, active, emitted, temporary_index, call_values)
    }

    fn emit_node(
        &self,
        node_id: &str,
        active: &mut HashSet<String>,
        emitted: &mut HashSet<String>,
        temporary_index: &mut usize,
        call_values: &mut HashMap<String, String>,
    ) -> Result<String, GraphError> {
        if !active.insert(node_id.to_string()) {
            return Err(GraphError::new(format!("Execution cycle detected at node '{node_id}'")));
        }
        if !emitted.insert(node_id.to_string()) {
            return Err(GraphError::new(format!("Execution node '{node_id}' is reached more than once; shared execution tails are not supported yet")));
        }
        let node = self.node(node_id);
        let mut output = String::new();
        match node.kind.as_str() {
            "call" => {
                let mut prelude = Vec::new();
                let call = self.call_statement(node, &mut prelude, temporary_index, call_values)?;
                for statement in prelude { output.push_str(&statement); output.push('\n'); }
                if !call.is_empty() { output.push_str(&call); output.push('\n'); }
                output.push_str(&self.emit_chain(node_id, "next", active, emitted, temporary_index, call_values)?);
            }
            "variable.set" => {
                let mut dependencies = HashSet::new();
                let mut prelude = Vec::new();
                let value = self.expression(node_id, "value", &mut dependencies, &mut prelude, temporary_index, call_values)?;
                for statement in prelude { output.push_str(&statement); output.push('\n'); }
                output.push_str(&format!("{} = {};\n", node.symbol, value));
                output.push_str(&self.emit_chain(node_id, "next", active, emitted, temporary_index, call_values)?);
            }
            "branch" => {
                let mut dependencies = HashSet::new();
                let mut prelude = Vec::new();
                let condition = self.expression(node_id, "condition", &mut dependencies, &mut prelude, temporary_index, call_values)?;
                for statement in prelude { output.push_str(&statement); output.push('\n'); }
                let then_body = self.emit_chain(node_id, "true", active, emitted, temporary_index, call_values)?;
                let else_body = self.emit_chain(node_id, "false", active, emitted, temporary_index, call_values)?;
                output.push_str(&format!("if ({condition}) {{\n{then_body}}} else {{\n{else_body}}}\n"));
                output.push_str(&self.emit_chain(node_id, "next", active, emitted, temporary_index, call_values)?);
            }
            "loop" => {
                if self.connection_to(node_id, "condition").is_none() {
                    return Err(GraphError::new(format!("Loop node '{node_id}' requires a connected Boolean condition")));
                }
                let condition = {
                    let mut dependencies = HashSet::new();
                    let mut prelude = Vec::new();
                    let expression = self.expression(node_id, "condition", &mut dependencies, &mut prelude, temporary_index, call_values)?;
                    if !prelude.is_empty() {
                        return Err(GraphError::new("Loop conditions cannot contain value-returning call nodes yet"));
                    }
                    expression
                };
                let body = self.emit_chain(node_id, "body", active, emitted, temporary_index, call_values)?;
                output.push_str(&format!("while ({condition}) {{\n{body}}}\n"));
                output.push_str(&self.emit_chain(node_id, "done", active, emitted, temporary_index, call_values)?);
            }
            "return" => {
                if self.connection_to(node_id, "value").is_some() {
                    let mut dependencies = HashSet::new();
                    let mut prelude = Vec::new();
                    let value = self.expression(node_id, "value", &mut dependencies, &mut prelude, temporary_index, call_values)?;
                    for statement in prelude { output.push_str(&statement); output.push('\n'); }
                    output.push_str(&format!("return {value};\n"));
                } else { output.push_str("return;\n"); }
            }
            "comment" => {}
            other => return Err(GraphError::new(format!("Node '{node_id}' of kind '{other}' cannot be used in an execution chain"))),
        }
        active.remove(node_id);
        Ok(output)
    }

    fn call_statement(
        &self,
        node: &Node,
        prelude: &mut Vec<String>,
        temporary_index: &mut usize,
        call_values: &mut HashMap<String, String>,
    ) -> Result<String, GraphError> {
        let parameter_types = node.data.get("parameterTypes").and_then(Json::array).unwrap_or(&[]);
        let parameter_names = node.data.get("parameterNames").and_then(Json::array).unwrap_or(&[]);
        if parameter_names.len() != parameter_types.len() {
            return Err(GraphError::new(format!("Call node '{}' has inconsistent parameter names and types", node.id)));
        }
        let mut arguments = Vec::new();
        for parameter in parameter_names {
            let name = parameter.string().ok_or_else(|| GraphError::new(format!("Call node '{}' has an invalid parameter name", node.id)))?;
            let mut active = HashSet::new();
            arguments.push(self.expression(&node.id, name, &mut active, prelude, temporary_index, call_values)?);
        }
        let call = format!("{}({})", node.symbol, arguments.join(", "));
        let return_type = node.data.get("returnType").and_then(Json::string).unwrap_or("void");
        if return_type != "void" && self.connection_from(&node.id, "value").is_some() {
            let temporary = format!("__raphoc_graph_value_{}", *temporary_index);
            *temporary_index += 1;
            prelude.push(format!("{return_type} {temporary} = {call};"));
            call_values.insert(node.id.clone(), temporary);
            Ok(String::new())
        } else {
            Ok(format!("{call};"))
        }
    }

    fn lower(&self) -> Result<String, GraphError> {
        let events: Vec<&Node> = self.nodes.iter().filter(|node| node.kind == "event").collect();
        if events.is_empty() { return Err(GraphError::new("A compilable graph requires at least one event node")); }
        let mut output = self.imports.iter().map(|import| format!("using {import};\n")).collect::<String>();
        output.push_str(&format!("// Generated from Raphoc Visual graph: {}\n", self.name.replace('\n', " ")));
        let mut emitted = HashSet::new();
        let mut event_names = HashSet::new();
        for (index, event) in events.iter().enumerate() {
            let event_name = match event.symbol.as_str() {
                "event.start" | "رویداد.آغاز" => "Start".to_string(),
                "event.update" | "رویداد.به‌روزرسانی" => "Update".to_string(),
                _ => event.data.get("functionName").and_then(Json::string)
                    .map(str::to_string).unwrap_or_else(|| format!("Event{}", index + 1)),
            };
            if !event_names.insert(event_name.clone()) {
                return Err(GraphError::new(format!("Multiple event nodes map to function '{event_name}'")));
            }
            output.push_str(&format!("void {event_name}() {{\n"));
            for (name, ty, default) in &self.variables {
                output.push_str(&format!("    {ty} {name} = {default};\n"));
            }
            let mut temporary_index = 0;
            let body = self.emit_chain(&event.id, "exec", &mut HashSet::new(), &mut emitted, &mut temporary_index, &mut HashMap::new())?;
            output.push_str(&body);
            output.push_str("}\n");
        }
        for node in &self.nodes {
            let is_executable = matches!(node.kind.as_str(), "variable.set" | "branch" | "loop" | "return") ||
                (node.kind == "call" && self.connection_to(&node.id, "exec").is_some());
            if is_executable && !emitted.contains(&node.id) {
                return Err(GraphError::new(format!("Execution node '{}' is not reachable from an event node", node.id)));
            }
        }
        Ok(output)
    }
}

fn node_pin(node: &Node, name: &str) -> Option<Pin> {
    let pin = match node.kind.as_str() {
        "event" if name == "exec" => Pin { direction: Direction::Output, kind: "exec".into() },
        "literal" | "variable.get" if name == "value" => {
            let ty = if node.kind == "literal" {
                node.data.get("valueType").and_then(Json::string).unwrap_or("number")
            } else {
                node.data.get("type").and_then(Json::string).unwrap_or("number")
            };
            Pin { direction: Direction::Output, kind: canonical_pin_type(ty).into() }
        }
        "operator" => match name {
            "left" | "right" => Pin { direction: Direction::Input, kind: canonical_pin_type(node.data.get("inputType").and_then(Json::string).unwrap_or("number")).into() },
            "value" => Pin { direction: Direction::Output, kind: canonical_pin_type(node.data.get("outputType").and_then(Json::string).unwrap_or("number")).into() },
            _ => return None,
        },
        "call" => {
            if name == "exec" { Pin { direction: Direction::Input, kind: "exec".into() } }
            else if name == "next" { Pin { direction: Direction::Output, kind: "exec".into() } }
            else if name == "value" && node.data.get("returnType").and_then(Json::string).is_some_and(|ty| ty != "void") {
                Pin { direction: Direction::Output, kind: canonical_pin_type(node.data.get("returnType").and_then(Json::string).unwrap()).into() }
            } else {
                let types = node.data.get("parameterTypes").and_then(Json::array)?;
                let names = node.data.get("parameterNames").and_then(Json::array)?;
                let index = names.iter().position(|value| value.string() == Some(name))?;
                let ty = types.get(index)?.string()?;
                Pin { direction: Direction::Input, kind: canonical_pin_type(ty).into() }
            }
        }
        "branch" => match name {
            "exec" => Pin { direction: Direction::Input, kind: "exec".into() },
            "condition" => Pin { direction: Direction::Input, kind: "bool".into() },
            "true" | "false" | "next" => Pin { direction: Direction::Output, kind: "exec".into() },
            _ => return None,
        },
        "loop" => match name {
            "exec" => Pin { direction: Direction::Input, kind: "exec".into() },
            "condition" => Pin { direction: Direction::Input, kind: "bool".into() },
            "body" | "done" => Pin { direction: Direction::Output, kind: "exec".into() },
            _ => return None,
        },
        "variable.set" => match name {
            "exec" | "value" => Pin { direction: Direction::Input, kind: if name == "exec" { "exec" } else { canonical_pin_type(node.data.get("type").and_then(Json::string).unwrap_or("number")) }.into() },
            "next" => Pin { direction: Direction::Output, kind: "exec".into() },
            _ => return None,
        },
        "return" => match name {
            "exec" => Pin { direction: Direction::Input, kind: "exec".into() },
            "value" => Pin { direction: Direction::Input, kind: "any".into() },
            _ => return None,
        },
        _ => return None,
    };
    Some(pin)
}

fn valid_type(value: &str) -> bool {
    let base = value.strip_suffix("[]").unwrap_or(value);
    valid_identifier_path(base) && !base.contains('[') && !base.contains(']')
}

fn default_value(ty: &str) -> Json {
    match ty {
        "bool" | "boolean" => Json::Bool(false),
        "string" | "text" | "char" | "character" => Json::String(String::new()),
        "int" | "integer" | "float" | "double" | "number" | "long" | "short" | "byte" => Json::Number("0".into()),
        _ => Json::Null,
    }
}

fn literal_source(value: &Json, ty: &str) -> Result<String, GraphError> {
    match canonical_pin_type(ty) {
        "number" => match value {
            Json::Number(number) if number.parse::<f64>().is_ok_and(f64::is_finite) => {
                let suffix = match ty { "float" => "f", "double" => "d", _ => "" };
                Ok(format!("{number}{suffix}"))
            }
            Json::Number(_) => Err(GraphError::new("Numeric graph values must be finite")),
            _ => Err(GraphError::new("Numeric graph values must be JSON numbers")),
        },
        "bool" => match value {
            Json::Bool(value) => Ok(value.to_string()),
            _ => Err(GraphError::new("Boolean graph values must be true or false")),
        },
        "string" => match value {
            Json::String(value) => Ok(quote_source_string(value)),
            _ => Err(GraphError::new("Text graph values must be JSON strings")),
        },
        _ if matches!(value, Json::Null) => Ok("null".into()),
        _ => Err(GraphError::new(format!("Unsupported graph literal type '{ty}'"))),
    }
}

pub fn lower_to_source(source: &str) -> Result<String, GraphError> {
    Graph::parse(source)?.lower()
}



#[derive(Clone)]
struct SourceFunctionSignature {
    parameters: Vec<(String, String)>,
    return_type: String,
}

#[derive(Clone)]
struct SourceEndpoint {
    node: String,
    pin: String,
}

struct SourceGraphBuilder {
    nodes: Vec<String>,
    connections: Vec<String>,
    variables: Vec<(String, String, String)>,
    variable_types: HashMap<String, String>,
    signatures: HashMap<String, SourceFunctionSignature>,
    next_id: usize,
}

impl SourceGraphBuilder {
    fn new(signatures: HashMap<String, SourceFunctionSignature>) -> Self {
        Self {
            nodes: Vec::new(),
            connections: Vec::new(),
            variables: Vec::new(),
            variable_types: HashMap::new(),
            signatures,
            next_id: 0,
        }
    }

    fn add_node(&mut self, kind: &str, symbol: &str, data: &str) -> String {
        let id = format!("node-{}", self.next_id);
        let x = 340 + (self.next_id % 4) * 220;
        let y = 80 + (self.next_id / 4) * 150;
        self.next_id += 1;
        self.nodes.push(format!(
            "{{\"id\":{},\"kind\":{},\"symbol\":{},\"position\":{{\"x\":{},\"y\":{}}},\"data\":{}}}",
            json_quote(&id), json_quote(kind), json_quote(symbol), x, y, data
        ));
        id
    }

    fn connect(&mut self, from_node: &str, from_pin: &str, to_node: &str, to_pin: &str) {
        self.connections.push(format!(
            "{{\"fromNode\":{},\"fromPin\":{},\"toNode\":{},\"toPin\":{}}}",
            json_quote(from_node), json_quote(from_pin), json_quote(to_node), json_quote(to_pin)
        ));
    }

    fn connect_exec(&mut self, previous: Option<SourceEndpoint>, node: &str) {
        if let Some(previous) = previous {
            self.connect(&previous.node, &previous.pin, node, "exec");
        }
    }

    fn expression_type(&self, expression: &Expr) -> Result<String, GraphError> {
        match expression {
            Expr::Located { expression, .. } | Expr::Group(expression) => self.expression_type(expression),
            Expr::Number(value) => Ok(source_number_type(value)?.into()),
            Expr::String(_) => Ok("string".into()),
            Expr::Boolean(_) => Ok("bool".into()),
            Expr::Name(name) => self.variable_types.get(name).cloned()
                .ok_or_else(|| GraphError::new(format!("Cannot export unresolved variable '{name}' to a graph"))),
            Expr::Binary { left, operator, right } => {
                if matches!(operator.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||") {
                    Ok("bool".into())
                } else if operator == "+" {
                    let left_type = self.expression_type(left)?;
                    let right_type = self.expression_type(right)?;
                    if left_type == "string" || right_type == "string" { Ok("string".into()) }
                    else if left_type == "double" || right_type == "double" { Ok("double".into()) }
                    else if left_type == "float" || right_type == "float" { Ok("float".into()) }
                    else { Ok("int".into()) }
                } else {
                    let left_type = self.expression_type(left)?;
                    let right_type = self.expression_type(right)?;
                    if left_type == "double" || right_type == "double" { Ok("double".into()) }
                    else if left_type == "float" || right_type == "float" { Ok("float".into()) }
                    else { Ok("int".into()) }
                }
            }
            Expr::Call { callee, .. } => {
                let name = expression_path(callee)
                    .ok_or_else(|| GraphError::new("Only named function calls can be exported to visual graphs"))?;
                self.signatures.get(&name).map(|signature| signature.return_type.clone())
                    .ok_or_else(|| GraphError::new(format!("Return type for call '{name}' is not known; declare its signature before exporting it")))
            }
            _ => Err(GraphError::new("This expression is outside the initial text-to-graph subset")),
        }
    }

    fn add_expression(&mut self, expression: &Expr) -> Result<SourceEndpoint, GraphError> {
        match expression {
            Expr::Located { expression, .. } | Expr::Group(expression) => self.add_expression(expression),
            Expr::Number(value) => {
                let normalized = normalize_graph_number(value)?;
                let numeric_type = source_number_type(value)?;
                let data = format!("{{\"valueType\":\"number\",\"numericType\":{},\"value\":{normalized}}}", json_quote(numeric_type));
                let id = self.add_node("literal", &normalized, &data);
                Ok(SourceEndpoint { node: id, pin: "value".into() })
            }
            Expr::String(value) => {
                let decoded = decode_source_string(value)?;
                let id = self.add_node("literal", "text", &format!("{{\"valueType\":\"string\",\"value\":{}}}", json_quote(&decoded)));
                Ok(SourceEndpoint { node: id, pin: "value".into() })
            }
            Expr::Boolean(value) => {
                let id = self.add_node("literal", if *value { "true" } else { "false" }, &format!("{{\"valueType\":\"bool\",\"value\":{value}}}"));
                Ok(SourceEndpoint { node: id, pin: "value".into() })
            }
            Expr::Name(name) => {
                let ty = self.variable_types.get(name).cloned()
                    .ok_or_else(|| GraphError::new(format!("Variable '{name}' has no graph declaration")))?;
                let id = self.add_node("variable.get", name, &format!("{{\"type\":{}}}", json_quote(&ty)));
                Ok(SourceEndpoint { node: id, pin: "value".into() })
            }
            Expr::Binary { left, operator, right } => {
                if !matches!(operator.as_str(), "+" | "-" | "*" | "/" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||") {
                    return Err(GraphError::new(format!("Operator '{operator}' is not supported by text-to-graph conversion")));
                }
                let left_type = self.expression_type(left)?;
                let right_type = self.expression_type(right)?;
                let input_type = if matches!(operator.as_str(), "&&" | "||") { "bool" }
                    else if left_type == "string" || right_type == "string" { "string" }
                    else { "number" };
                let output_type = self.expression_type(expression)?;
                let data = format!(
                    "{{\"operator\":{},\"inputType\":{},\"outputType\":{}}}",
                    json_quote(operator), json_quote(input_type), json_quote(&output_type)
                );
                let id = self.add_node("operator", operator, &data);
                let left_node = self.add_expression(left)?;
                let right_node = self.add_expression(right)?;
                self.connect(&left_node.node, &left_node.pin, &id, "left");
                self.connect(&right_node.node, &right_node.pin, &id, "right");
                Ok(SourceEndpoint { node: id, pin: "value".into() })
            }
            Expr::Call { callee, arguments } => self.add_call_value(callee, arguments),
            _ => Err(GraphError::new("This expression is outside the initial text-to-graph subset")),
        }
    }

    fn add_call_value(&mut self, callee: &Expr, arguments: &[Expr]) -> Result<SourceEndpoint, GraphError> {
        let name = expression_path(callee)
            .ok_or_else(|| GraphError::new("Only named function calls can be exported to visual graphs"))?;
        let signature = self.signatures.get(&name).cloned()
            .ok_or_else(|| GraphError::new(format!("Return type for call '{name}' is not known; declare its signature before exporting it")))?;
        if signature.return_type == "void" || signature.parameters.len() != arguments.len() {
            return Err(GraphError::new(format!("Call '{name}' cannot be represented as a value node")));
        }
        let parameter_names: Vec<String> = signature.parameters.iter().map(|(name, _)| name.clone()).collect();
        let parameter_types: Vec<String> = signature.parameters.iter().map(|(_, ty)| ty.clone()).collect();
        let data = format!(
            "{{\"parameterTypes\":[{}],\"parameterNames\":[{}],\"returnType\":{}}}",
            parameter_types.iter().map(|ty| json_quote(ty)).collect::<Vec<_>>().join(","),
            parameter_names.iter().map(|name| json_quote(name)).collect::<Vec<_>>().join(","),
            json_quote(&signature.return_type)
        );
        let id = self.add_node("call", &name, &data);
        for (argument, parameter_name) in arguments.iter().zip(parameter_names.iter()) {
            let value = self.add_expression(argument)?;
            self.connect(&value.node, &value.pin, &id, parameter_name);
        }
        Ok(SourceEndpoint { node: id, pin: "value".into() })
    }

    fn add_call_statement(&mut self, callee: &Expr, arguments: &[Expr], previous: Option<SourceEndpoint>) -> Result<SourceEndpoint, GraphError> {
        let name = expression_path(callee)
            .ok_or_else(|| GraphError::new("Only named function calls can be exported to visual graphs"))?;
        let signature = self.signatures.get(&name).cloned();
        if signature.as_ref().is_some_and(|signature| signature.parameters.len() != arguments.len()) {
            return Err(GraphError::new(format!("Call '{name}' has an argument count that does not match its declaration")));
        }
        let (parameter_names, parameter_types) = if let Some(signature) = signature {
            (
                signature.parameters.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>(),
                signature.parameters.iter().map(|(_, ty)| ty.clone()).collect::<Vec<_>>(),
            )
        } else {
            let mut types = Vec::new();
            for argument in arguments { types.push(self.expression_type(argument)?); }
            ((0..arguments.len()).map(|index| format!("arg{index}")).collect(), types)
        };
        let data = format!(
            "{{\"parameterTypes\":[{}],\"parameterNames\":[{}]}}",
            parameter_types.iter().map(|ty| json_quote(ty)).collect::<Vec<_>>().join(","),
            parameter_names.iter().map(|name| json_quote(name)).collect::<Vec<_>>().join(",")
        );
        let id = self.add_node("call", &name, &data);
        self.connect_exec(previous, &id);
        for (argument, parameter_name) in arguments.iter().zip(parameter_names.iter()) {
            let value = self.add_expression(argument)?;
            self.connect(&value.node, &value.pin, &id, parameter_name);
        }
        Ok(SourceEndpoint { node: id, pin: "next".into() })
    }

    fn add_assignment(&mut self, name: &str, value: &Expr, previous: Option<SourceEndpoint>) -> Result<SourceEndpoint, GraphError> {
        let ty = self.variable_types.get(name).cloned()
            .ok_or_else(|| GraphError::new(format!("Assignment target '{name}' is not a declared graph variable")))?;
        let data = format!("{{\"type\":{}}}", json_quote(&ty));
        let id = self.add_node("variable.set", name, &data);
        self.connect_exec(previous, &id);
        let expression = self.add_expression(value)?;
        self.connect(&expression.node, &expression.pin, &id, "value");
        Ok(SourceEndpoint { node: id, pin: "next".into() })
    }

    fn add_variable(&mut self, name: &str, declared_type: &str, initializer: &Option<Expr>, previous: Option<SourceEndpoint>) -> Result<Option<SourceEndpoint>, GraphError> {
        if self.variable_types.contains_key(name) {
            return Err(GraphError::new(format!("Variable '{name}' is declared more than once in the graph")));
        }
        let ty = if declared_type == "var" {
            let initializer = initializer.as_ref().ok_or_else(|| GraphError::new(format!("Inferred variable '{name}' requires an initializer")))?;
            self.expression_type(initializer)?
        } else { declared_type.to_string() };
        if !valid_type(&ty) { return Err(GraphError::new(format!("Variable '{name}' has unsupported type '{ty}'"))); }
        self.variable_types.insert(name.to_string(), ty.clone());

        let literal_default = initializer.as_ref().and_then(|expression| literal_graph_default(expression, &ty).ok().flatten());
        let default = literal_default.unwrap_or_else(|| default_graph_default(&ty));
        self.variables.push((name.to_string(), ty.clone(), default));

        if let Some(initializer) = initializer {
            if literal_graph_default(initializer, &ty)?.is_none() {
                let endpoint = self.add_assignment(name, initializer, previous)?;
                return Ok(Some(endpoint));
            }
        }
        Ok(previous)
    }

    fn add_statement(&mut self, statement: &Statement, previous: Option<SourceEndpoint>, allow_declaration: bool) -> Result<Option<SourceEndpoint>, GraphError> {
        match statement {
            Statement::Located { statement, .. } => self.add_statement(statement, previous, allow_declaration),
            Statement::Block(statements) => self.add_sequence(statements, previous, false),
            Statement::Variable { name, ty, initializer } => {
                if !allow_declaration {
                    return Err(GraphError::new(format!("Nested local declaration '{name}' is outside the initial text-to-graph subset")));
                }
                self.add_variable(name, ty, initializer, previous)
            }
            Statement::Expression(expression) => match unlocated_expr(expression) {
                Expr::Call { callee, arguments } => self.add_call_statement(callee, arguments, previous).map(Some),
                Expr::Binary { left, operator, right } if operator == "=" => {
                    let Expr::Name(name) = unlocated_expr(left) else {
                        return Err(GraphError::new("Only direct variable assignments can be exported to visual graphs"));
                    };
                    self.add_assignment(name, right, previous).map(Some)
                }
                _ => Err(GraphError::new("Only function calls and direct variable assignments can be exported as statements")),
            }
            Statement::If { condition, then_branch, else_branch } => {
                let condition_value = self.add_expression(condition)?;
                let id = self.add_node("branch", "if", "{}");
                self.connect_exec(previous, &id);
                self.connect(&condition_value.node, &condition_value.pin, &id, "condition");
                let then_statements = statement_slice(then_branch);
                let then_end = self.add_sequence(then_statements, Some(SourceEndpoint { node: id.clone(), pin: "true".into() }), false)?;
                let else_end = if let Some(branch) = else_branch {
                    self.add_sequence(statement_slice(branch), Some(SourceEndpoint { node: id.clone(), pin: "false".into() }), false)?
                } else {
                    Some(SourceEndpoint { node: id.clone(), pin: "false".into() })
                };
                if then_end.is_none() && else_end.is_none() { Ok(None) }
                else { Ok(Some(SourceEndpoint { node: id, pin: "next".into() })) }
            }
            Statement::While { condition, body } => {
                let condition_value = self.add_expression(condition)?;
                let id = self.add_node("loop", "while", "{}");
                self.connect_exec(previous, &id);
                self.connect(&condition_value.node, &condition_value.pin, &id, "condition");
                self.add_sequence(statement_slice(body), Some(SourceEndpoint { node: id.clone(), pin: "body".into() }), false)?;
                Ok(Some(SourceEndpoint { node: id, pin: "done".into() }))
            }
            Statement::Return(None) => {
                let id = self.add_node("return", "return", "{}");
                self.connect_exec(previous, &id);
                Ok(None)
            }
            Statement::Return(Some(_)) => Err(GraphError::new("Non-void returns cannot be represented by the current event graph format")),
            Statement::Break | Statement::Continue | Statement::For { .. } =>
                Err(GraphError::new("For loops, break and continue are outside the initial text-to-graph subset")),
            _ => Err(GraphError::new("This statement is outside the initial text-to-graph subset")),
        }
    }

    fn add_sequence(&mut self, statements: &[Statement], mut previous: Option<SourceEndpoint>, allow_declarations: bool) -> Result<Option<SourceEndpoint>, GraphError> {
        for statement in statements {
            if previous.is_none() {
                return Err(GraphError::new("Unreachable statements after a return cannot be exported to a visual graph"));
            }
            previous = self.add_statement(statement, previous, allow_declarations)?;
        }
        Ok(previous)
    }

    fn finish(self, function_name: &str, source_language: &str, imports: &[String]) -> String {
        let (event_symbol, event_data) = match function_name {
            "Start" => ("event.start", "{}".to_string()),
            "Update" => ("event.update", "{}".to_string()),
            other => ("event.custom", format!("{{\"functionName\":{}}}", json_quote(other))),
        };
        let mut nodes = self.nodes;
        let event_id = "event-entry";
        nodes.insert(0, format!(
            "{{\"id\":{},\"kind\":\"event\",\"symbol\":{},\"position\":{{\"x\":80,\"y\":80}},\"data\":{}}}",
            json_quote(event_id), json_quote(event_symbol), event_data
        ));
        let variables = self.variables.iter().map(|(name, ty, default)| format!(
            "{{\"name\":{},\"type\":{},\"default\":{}}}",
            json_quote(name), json_quote(ty), default
        )).collect::<Vec<_>>().join(",");
        format!(
            "{{\n  \"formatVersion\": 1,\n  \"sourceLanguage\": {},\n  \"name\": {},\n  \"nodes\": [{}],\n  \"connections\": [{}],\n  \"variables\": [{}],\n  \"metadata\": {{\"generator\":\"Raphoc text-to-graph\",\"imports\":[{}]}}\n}}\n",
            json_quote(source_language), json_quote(function_name), nodes.join(","), self.connections.join(","), variables,
            imports.iter().map(|import| json_quote(import)).collect::<Vec<_>>().join(",")
        )
    }
}

fn unlocated_expr(mut expression: &Expr) -> &Expr {
    while let Expr::Located { expression: inner, .. } = expression { expression = inner; }
    expression
}

fn statement_slice(statement: &Statement) -> &[Statement] {
    match statement {
        Statement::Block(statements) => statements,
        Statement::Located { statement, .. } => statement_slice(statement),
        other => std::slice::from_ref(other),
    }
}

fn expression_path(expression: &Expr) -> Option<String> {
    match unlocated_expr(expression) {
        Expr::Name(name) => Some(name.clone()),
        Expr::Member { object, name } => Some(format!("{}.{}", expression_path(object)?, name)),
        _ => None,
    }
}

fn json_quote(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            c if c.is_control() => output.push_str(&format!("\\u{:04X}", c as u32)),
            c => output.push(c),
        }
    }
    output.push('"');
    output
}

fn source_number_type(value: &str) -> Result<&'static str, GraphError> {
    let normalized = normalize_graph_number(value)?;
    if value.ends_with('f') || value.ends_with('F') {
        Ok("float")
    } else if value.ends_with('d') || value.ends_with('D') ||
        normalized.contains('.') || normalized.contains('e') || normalized.contains('E') {
        Ok("double")
    } else {
        Ok("int")
    }
}

fn normalize_graph_number(value: &str) -> Result<String, GraphError> {
    let normalized: String = value.chars()
        .filter(|character| *character != '_' && *character != '٬')
        .map(|character| match character {
            '۰'..='۹' => char::from_u32('0' as u32 + character as u32 - '۰' as u32).unwrap(),
            '٠'..='٩' => char::from_u32('0' as u32 + character as u32 - '٠' as u32).unwrap(),
            '٫' => '.',
            other => other,
        }).collect();
    let normalized = normalized.trim_end_matches(['f', 'F', 'd', 'D', 'u', 'U', 'l', 'L']).to_string();
    if normalized.parse::<f64>().is_ok_and(f64::is_finite) { Ok(normalized) }
    else { Err(GraphError::new(format!("Number literal '{value}' cannot be represented as a finite JSON number"))) }
}

fn decode_source_string(value: &str) -> Result<String, GraphError> {
    let inner = value.strip_prefix('"').and_then(|value| value.strip_suffix('"'))
        .ok_or_else(|| GraphError::new("Malformed source string literal"))?;
    let mut chars = inner.chars();
    let mut output = String::new();
    while let Some(character) = chars.next() {
        if character != '\\' { output.push(character); continue; }
        match chars.next() {
            Some('"') => output.push('"'),
            Some('\\') => output.push('\\'),
            Some('n') => output.push('\n'),
            Some('r') => output.push('\r'),
            Some('t') => output.push('\t'),
            Some('0') => output.push('\0'),
            Some('\'') => output.push('\''),
            Some('u') => {
                if chars.next() != Some('{') { return Err(GraphError::new("Unsupported Unicode escape in source string")); }
                let mut digits = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(digit) if digit.is_ascii_hexdigit() => digits.push(digit),
                        _ => return Err(GraphError::new("Malformed Unicode scalar escape in source string")),
                    }
                }
                let scalar = u32::from_str_radix(&digits, 16).map_err(|_| GraphError::new("Malformed Unicode scalar escape in source string"))?;
                output.push(char::from_u32(scalar).ok_or_else(|| GraphError::new("Invalid Unicode scalar in source string"))?);
            }
            _ => return Err(GraphError::new("Unsupported escape in source string literal")),
        }
    }
    Ok(output)
}

fn default_graph_default(ty: &str) -> String {
    match canonical_pin_type(ty) {
        "bool" => "false".into(),
        "string" => json_quote(""),
        "number" => "0".into(),
        _ => "null".into(),
    }
}

fn literal_graph_default(expression: &Expr, ty: &str) -> Result<Option<String>, GraphError> {
    match unlocated_expr(expression) {
        Expr::Number(value) => Ok(Some(normalize_graph_number(value)?)),
        Expr::String(value) => Ok(Some(json_quote(&decode_source_string(value)?))),
        Expr::Boolean(value) => Ok(Some(value.to_string())),
        _ => {
            let _ = ty;
            Ok(None)
        }
    }
}

pub fn source_to_graph(program: &Program, source_language: &str) -> Result<String, GraphError> {
    if !matches!(source_language, "en" | "fa" | "mixed") {
        return Err(GraphError::new("source language must be 'en', 'fa' or 'mixed'"));
    }
    let functions: Vec<&Function> = program.items.iter().filter_map(|item| match item {
        Item::Function(function) => Some(function),
        _ => None,
    }).collect();
    if program.items.iter().any(|item| !matches!(item, Item::Function(_) | Item::Import(_))) {
        return Err(GraphError::new("Classes, structs and interfaces are outside the initial text-to-graph subset"));
    }
    if functions.len() != 1 {
        return Err(GraphError::new("Text-to-graph currently requires exactly one top-level function"));
    }
    let function = functions[0];
    if function.return_type != "void" || !function.parameters.is_empty() {
        return Err(GraphError::new("Text-to-graph event functions must return void and have no parameters"));
    }
    let mut signatures = HashMap::new();
    for candidate in &functions {
        signatures.insert(candidate.name.clone(), SourceFunctionSignature {
            parameters: candidate.parameters.iter().map(|parameter| (parameter.name.clone(), parameter.ty.clone())).collect(),
            return_type: candidate.return_type.clone(),
        });
    }
    let mut builder = SourceGraphBuilder::new(signatures);
    let imports = program.items.iter().filter_map(|item| match item {
        Item::Import(import) => Some(import.clone()),
        _ => None,
    }).collect::<Vec<_>>();
    let event_id = "event-entry".to_string();
    builder.add_sequence(&function.body, Some(SourceEndpoint { node: event_id, pin: "exec".into() }), true)?;
    Ok(builder.finish(&function.name, source_language, &imports))
}

#[cfg(test)]
mod tests {
    use super::{lower_to_source, source_to_graph, JsonParser};

    fn validate_graph_pipeline(graph: &str) -> String {
        let source = lower_to_source(graph).unwrap();
        let tokens = crate::lexer::lex(&source).unwrap();
        let program = crate::parser::Parser::new(tokens).parse_program().unwrap();
        crate::semantic::validate(&program).unwrap();
        crate::typecheck::check(&program).unwrap();
        let module = crate::ir::lower(&program);
        crate::ir_verify::verify(&module).unwrap();
        source
    }

    const MOVEMENT: &str = r#"{
      "formatVersion":1,"sourceLanguage":"fa","name":"حرکت",
      "nodes":[
        {"id":"event","kind":"event","symbol":"event.update","position":{"x":0,"y":0}},
        {"id":"speed","kind":"variable.get","symbol":"سرعت","position":{"x":0,"y":1},"data":{"type":"float"}},
        {"id":"delta","kind":"call","symbol":"زمان.گام","position":{"x":1,"y":1},"data":{"returnType":"float"}},
        {"id":"mul","kind":"operator","symbol":"*","position":{"x":2,"y":1},"data":{"operator":"multiply","inputType":"float","outputType":"float"}},
        {"id":"move","kind":"call","symbol":"حرکت","position":{"x":3,"y":0},"data":{"parameterTypes":["float"],"parameterNames":["distance"]}}
      ],
      "connections":[
        {"fromNode":"event","fromPin":"exec","toNode":"move","toPin":"exec"},
        {"fromNode":"speed","fromPin":"value","toNode":"mul","toPin":"left"},
        {"fromNode":"delta","fromPin":"value","toNode":"mul","toPin":"right"},
        {"fromNode":"mul","fromPin":"value","toNode":"move","toPin":"distance"}
      ],
      "variables":[{"name":"سرعت","type":"float","default":5.0}]
    }"#;

    #[test]
    fn exports_while_loops_to_condition_driven_graphs() {
        let source = r#"using Raphoc.Core;
void Start() { while (false) { Print("tick"); } Print("done"); }"#;
        let tokens = crate::lexer::lex(source).unwrap();
        let program = crate::parser::Parser::new(tokens).parse_program().unwrap();
        crate::semantic::validate(&program).unwrap();
        crate::typecheck::check(&program).unwrap();
        let graph = source_to_graph(&program, "en").unwrap();
        let generated = validate_graph_pipeline(&graph);
        assert!(generated.contains("while (false)"));
        assert!(generated.find("Print(\"done\");").unwrap() > generated.find("while (false)").unwrap());
    }

    #[test]
    fn preserves_imports_when_exporting_text_to_graph() {
        let source = r#"using Raphoc.Core;
using My.Game;
void Start() { My.Game.Audio.Play(); }"#;
        let tokens = crate::lexer::lex(source).unwrap();
        let program = crate::parser::Parser::new(tokens).parse_program().unwrap();
        crate::semantic::validate(&program).unwrap();
        crate::typecheck::check(&program).unwrap();
        let graph = source_to_graph(&program, "en").unwrap();
        assert!(graph.contains("\"imports\":[\"Raphoc.Core\",\"My.Game\"]"));
        let generated = lower_to_source(&graph).unwrap();
        assert!(generated.contains("using My.Game;"));
    }

    #[test]
    fn preserves_float_suffixes_in_text_to_graph_round_trips() {
        let source = r#"using Raphoc.Core;
void Start() { Print(5f); }"#;
        let tokens = crate::lexer::lex(source).unwrap();
        let program = crate::parser::Parser::new(tokens).parse_program().unwrap();
        crate::semantic::validate(&program).unwrap();
        crate::typecheck::check(&program).unwrap();
        let graph = source_to_graph(&program, "en").unwrap();
        assert!(graph.contains("\"numericType\":\"float\""));
        let round_trip_source = validate_graph_pipeline(&graph);
        assert!(round_trip_source.contains("Print(5f);"));
    }

    #[test]
    fn exports_persian_source_with_original_identifiers_and_imports() {
        let source = r#"استفاده رافوک.پایه؛
تهی آغاز() {
    عدد امتیاز = ۱۰؛
    امتیاز = امتیاز + ۵؛
    اگر (امتیاز > ۱۰) {
        چاپ("برد")؛
    } وگرنه {
        چاپ("دوباره")؛
    }
}"#;
        let tokens = crate::lexer::lex(source).unwrap();
        let program = crate::parser::Parser::new(tokens).parse_program().unwrap();
        crate::semantic::validate(&program).unwrap();
        crate::typecheck::check(&program).unwrap();
        let graph = source_to_graph(&program, "fa").unwrap();
        let generated = validate_graph_pipeline(&graph);
        assert!(generated.contains("void آغاز()"));
        assert!(generated.contains("int امتیاز = 10;"));
        assert!(generated.contains("چاپ(\"برد\");"));
        assert!(graph.contains("\"sourceLanguage\": \"fa\""));
    }

    #[test]
    fn converts_supported_source_to_graph_and_back_through_verified_ir() {
        let source = r#"using Raphoc.Core;
void Start() {
    int score = 10;
    score = score + 5;
    if (score > 10) {
        Print("win");
    } else {
        Print("retry");
    }
}"#;
        let tokens = crate::lexer::lex(source).unwrap();
        let program = crate::parser::Parser::new(tokens).parse_program().unwrap();
        crate::semantic::validate(&program).unwrap();
        crate::typecheck::check(&program).unwrap();

        let graph = source_to_graph(&program, "en").unwrap();
        let round_trip_source = validate_graph_pipeline(&graph);
        assert!(round_trip_source.contains("int score = 10;"));
        assert!(round_trip_source.contains("score = (score + 5);"));
        assert!(round_trip_source.contains("if ((score > 10))"));
        assert!(round_trip_source.contains("Print(\"win\");"));
    }

    #[test]
    fn parses_unicode_json_and_surrogate_pairs() {
        let value = JsonParser::new(r#"{"text":"فارسی \uD83D\uDE80"}"#).parse().unwrap();
        assert_eq!(value.get("text").and_then(super::Json::string), Some("فارسی 🚀"));
    }

    #[test]
    fn lowers_sample_graph_to_compilable_source() {
        let source = lower_to_source(MOVEMENT).unwrap();
        assert!(source.contains("void Update()"));
        assert!(source.contains("float سرعت = 5.0f;"));
        assert!(source.contains("float __raphoc_graph_value_0 = زمان.گام();"));
        assert!(source.contains("حرکت((سرعت * __raphoc_graph_value_0));"));
    }

    #[test]
    fn evaluates_execution_call_results_once_and_reuses_the_value() {
        let graph = r#"{
          "formatVersion":1,"sourceLanguage":"en",
          "nodes":[
            {"id":"event","kind":"event","symbol":"event.start","position":{"x":0,"y":0}},
            {"id":"read","kind":"call","symbol":"fetch","position":{"x":1,"y":0},"data":{"returnType":"float"}},
            {"id":"consume","kind":"call","symbol":"consume","position":{"x":2,"y":0},"data":{"parameterTypes":["float"],"parameterNames":["item"]}}
          ],
          "connections":[
            {"fromNode":"event","fromPin":"exec","toNode":"read","toPin":"exec"},
            {"fromNode":"read","fromPin":"next","toNode":"consume","toPin":"exec"},
            {"fromNode":"read","fromPin":"value","toNode":"consume","toPin":"item"}
          ]
        }"#;
        let source = lower_to_source(graph).unwrap();
        assert_eq!(source.matches("fetch()").count(), 1);
        assert!(source.contains("float __raphoc_graph_value_0 = fetch();"));
        assert!(source.contains("consume(__raphoc_graph_value_0);"));
    }

    #[test]
    fn infers_default_variable_declarations_from_variable_nodes() {
        let graph = MOVEMENT.replace(
            r#""variables":[{"name":"سرعت","type":"float","default":5.0}]"#,
            r#""variables":[] "#
        );
        let source = lower_to_source(&graph).unwrap();
        assert!(source.contains("float سرعت = 0f;"));
    }

    #[test]
    fn rejects_non_finite_graph_variable_defaults() {
        let graph = MOVEMENT.replace("5.0", "1e9999");
        assert!(lower_to_source(&graph).unwrap_err().message.contains("finite"));
    }

    #[test]
    fn preserves_statement_order_after_branch_nodes() {
        let graph = r#"{
          "formatVersion":1,"sourceLanguage":"en",
          "nodes":[
            {"id":"event","kind":"event","symbol":"event.start","position":{"x":0,"y":0}},
            {"id":"condition","kind":"literal","symbol":"true","position":{"x":1,"y":0},"data":{"valueType":"bool","value":true}},
            {"id":"branch","kind":"branch","symbol":"if","position":{"x":2,"y":0}},
            {"id":"yes","kind":"call","symbol":"when_true","position":{"x":3,"y":0}},
            {"id":"no","kind":"call","symbol":"when_false","position":{"x":3,"y":1}},
            {"id":"after","kind":"call","symbol":"after_branch","position":{"x":4,"y":0}}
          ],
          "connections":[
            {"fromNode":"event","fromPin":"exec","toNode":"branch","toPin":"exec"},
            {"fromNode":"condition","fromPin":"value","toNode":"branch","toPin":"condition"},
            {"fromNode":"branch","fromPin":"true","toNode":"yes","toPin":"exec"},
            {"fromNode":"branch","fromPin":"false","toNode":"no","toPin":"exec"},
            {"fromNode":"branch","fromPin":"next","toNode":"after","toPin":"exec"}
          ]
        }"#;
        let source = validate_graph_pipeline(graph);
        let branch_end = source.find("} else {").unwrap();
        let continuation = source.find("after_branch();").unwrap();
        assert!(continuation > branch_end);
    }

    #[test]
    fn lowers_condition_driven_loops_and_done_continuations() {
        let graph = r#"{
          "formatVersion":1,"sourceLanguage":"en",
          "nodes":[
            {"id":"event","kind":"event","symbol":"event.start","position":{"x":0,"y":0}},
            {"id":"condition","kind":"literal","symbol":"true","position":{"x":1,"y":0},"data":{"valueType":"bool","value":false}},
            {"id":"loop","kind":"loop","symbol":"while","position":{"x":2,"y":0}},
            {"id":"body","kind":"call","symbol":"tick","position":{"x":3,"y":0}},
            {"id":"done","kind":"call","symbol":"finished","position":{"x":4,"y":0}}
          ],
          "connections":[
            {"fromNode":"event","fromPin":"exec","toNode":"loop","toPin":"exec"},
            {"fromNode":"condition","fromPin":"value","toNode":"loop","toPin":"condition"},
            {"fromNode":"loop","fromPin":"body","toNode":"body","toPin":"exec"},
            {"fromNode":"loop","fromPin":"done","toNode":"done","toPin":"exec"}
          ]
        }"#;
        let source = validate_graph_pipeline(graph);
        assert!(source.contains("while (false)"));
        assert!(source.contains("tick();"));
        assert!(source.contains("finished();"));
        assert!(source.find("finished();").unwrap() > source.find("while (false)").unwrap());
    }

    #[test]
    fn supports_custom_event_function_names() {
        let graph = r#"{
          "formatVersion":1,"sourceLanguage":"en",
          "nodes":[
            {"id":"event","kind":"event","symbol":"event.custom","position":{"x":0,"y":0},"data":{"functionName":"Tick"}}
          ],
          "connections":[]
        }"#;
        assert!(lower_to_source(graph).unwrap().contains("void Tick()"));
    }

    #[test]
    fn rejects_dangling_and_type_incompatible_connections() {
        let source = MOVEMENT.replace(r#""toNode":"move","toPin":"distance""#, r#""toNode":"missing","toPin":"distance""#);
        assert!(lower_to_source(&source).unwrap_err().message.contains("missing target node"));
        let source = MOVEMENT.replace(r#""inputType":"float""#, r#""inputType":"bool""#);
        assert!(lower_to_source(&source).unwrap_err().message.contains("incompatible types"));
    }

    #[test]
    fn rejects_execution_cycles_and_unreachable_nodes() {
        let source = MOVEMENT.replace(r#""toNode":"move","toPin":"exec""#, r#""toNode":"move","toPin":"exec""#)
            .replace(r#""fromNode":"event","fromPin":"exec","toNode":"move","toPin":"exec""#, r#""fromNode":"move","fromPin":"next","toNode":"move","toPin":"exec""#);
        assert!(lower_to_source(&source).is_err());
    }
}
