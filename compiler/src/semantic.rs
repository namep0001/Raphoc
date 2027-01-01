use std::collections::{HashMap, HashSet};
use crate::parser::{Expr, Function, Item, Member, Program, Statement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl SemanticError {
    fn at(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self { message: message.into(), line, column }
    }

    fn unknown(message: impl Into<String>) -> Self {
        Self::at(message, 1, 1)
    }
}

fn validate_function(function: &Function) -> Result<(), SemanticError> {
    let mut parameters = HashSet::new();
    for parameter in &function.parameters {
        if !parameters.insert(parameter.name.as_str()) {
            return Err(SemanticError::at(
                format!("نام ورودی «{}» بیش از یک بار آمده است", parameter.name),
                function.line,
                function.column,
            ));
        }
    }
    // Parameters and declarations directly inside the function body share
    // the same lexical scope. Nested blocks and branch bodies are validated
    // independently by validate_statements.
    for statement in &function.body {
        let declaration = match statement {
            Statement::Located { statement, line, column } => match statement.as_ref() {
                Statement::Variable { name, .. } => Some((name.as_str(), *line, *column)),
                _ => None,
            },
            Statement::Variable { name, .. } => Some((name.as_str(), function.line, function.column)),
            _ => None,
        };
        if let Some((name, line, column)) = declaration {
            if !parameters.insert(name) {
                return Err(SemanticError::at(
                    format!("نام متغیر «{name}» در محدودهٔ تابع تکراری است"),
                    line,
                    column,
                ));
            }
        }
    }
    validate_statements(&function.body, function.return_type == "void", 0)
}

fn validate_statements(
    statements: &[Statement],
    is_void: bool,
    loop_depth: usize,
) -> Result<(), SemanticError> {
    let mut locals = HashSet::new();
    for statement in statements {
        match statement {
            Statement::Located { statement, line, column } => {
                if let Statement::Variable { name, .. } = statement.as_ref() {
                    if !locals.insert(name.as_str()) {
                        return Err(SemanticError::at(
                            format!("نام متغیر «{name}» در این بخش تکرار شده است"),
                            *line,
                            *column,
                        ));
                    }
                } else {
                    validate_statement(statement, is_void, loop_depth, *line, *column)?;
                }
            }
            Statement::Variable { name, .. } => {
                if !locals.insert(name.as_str()) {
                    return Err(SemanticError::unknown(
                        format!("نام متغیر «{name}» در این بخش تکرار شده است"),
                    ));
                }
            }
            Statement::Return(value) => validate_return(value, is_void, 1, 1)?,
            Statement::Block(inner) => validate_statements(inner, is_void, loop_depth)?,
            Statement::If { then_branch, else_branch, .. } => {
                validate_statement(then_branch, is_void, loop_depth, 1, 1)?;
                if let Some(branch) = else_branch {
                    validate_statement(branch, is_void, loop_depth, 1, 1)?;
                }
            }
            Statement::While { body, .. } => {
                validate_statement(body, is_void, loop_depth + 1, 1, 1)?
            }
            Statement::DoWhile { body, .. } => {
                validate_statement(body, is_void, loop_depth + 1, 1, 1)?
            }
            Statement::For { initializer, body, .. } => {
                if let Some(initializer) = initializer {
                    validate_statement(initializer, is_void, loop_depth, 1, 1)?;
                }
                validate_statement(body, is_void, loop_depth + 1, 1, 1)?;
            }
            Statement::Break | Statement::Continue if loop_depth == 0 => {
                return Err(SemanticError::unknown(
                    "دستور شکستن یا ادامه دادن تنها درون حلقه مجاز است",
                ));
            }
            Statement::Break | Statement::Continue | Statement::Expression(_) => {}
        }
    }
    Ok(())
}

fn validate_return(
    value: &Option<Expr>,
    is_void: bool,
    line: usize,
    column: usize,
) -> Result<(), SemanticError> {
    if is_void && value.is_some() {
        Err(SemanticError::at(
            "تابع بی‌بازگشت نمی‌تواند مقداری بازگرداند",
            line,
            column,
        ))
    } else if !is_void && value.is_none() {
        Err(SemanticError::at(
            "این تابع باید مقداری بازگرداند",
            line,
            column,
        ))
    } else {
        Ok(())
    }
}

fn validate_statement(
    statement: &Statement,
    is_void: bool,
    loop_depth: usize,
    line: usize,
    column: usize,
) -> Result<(), SemanticError> {
    match statement {
        Statement::Located { statement, line, column } => {
            validate_statement(statement, is_void, loop_depth, *line, *column)
        }
        Statement::Block(inner) => validate_statements(inner, is_void, loop_depth),
        Statement::Return(value) => validate_return(value, is_void, line, column),
        Statement::If { then_branch, else_branch, .. } => {
            validate_statement(then_branch, is_void, loop_depth, line, column)?;
            if let Some(branch) = else_branch {
                validate_statement(branch, is_void, loop_depth, line, column)?;
            }
            Ok(())
        }
        Statement::While { body, .. } => {
            validate_statement(body, is_void, loop_depth + 1, line, column)
        }
        Statement::DoWhile { body, .. } => {
            validate_statement(body, is_void, loop_depth + 1, line, column)
        }
        Statement::For { initializer, body, .. } => {
            if let Some(initializer) = initializer {
                validate_statement(initializer, is_void, loop_depth, line, column)?;
            }
            validate_statement(body, is_void, loop_depth + 1, line, column)
        }
        Statement::Break | Statement::Continue if loop_depth == 0 => Err(
            SemanticError::at(
                "دستور شکستن یا ادامه دادن تنها درون حلقه مجاز است",
                line,
                column,
            ),
        ),
        Statement::Break
        | Statement::Continue
        | Statement::Variable { .. }
        | Statement::Expression(_) => Ok(()),
    }
}

pub fn validate(program: &Program) -> Result<(), SemanticError> {
    let mut imports = HashSet::new();
    let mut classes = HashSet::new();
    let mut functions: HashMap<&str, HashSet<Vec<&str>>> = HashMap::new();

    for item in &program.items {
        match item {
            Item::Import(path) => {
                if !imports.insert(path.as_str()) {
                    return Err(SemanticError::unknown(format!(
                        "فضای نام «{path}» دوبار وارد شده است"
                    )));
                }
            }
            Item::Class { name, members, .. }
            | Item::Struct { name, members, .. }
            | Item::Interface { name, members, .. } => {
                if !classes.insert(name.as_str()) {
                    return Err(SemanticError::unknown(format!(
                        "ردهٔ «{name}» دوبار تعریف شده است"
                    )));
                }
                let mut member_names = HashSet::new();
                let mut method_names = HashSet::new();
                let mut method_signatures = HashSet::new();
                let mut constructor_signatures = HashSet::new();

                for member in members {
                    match member {
                        Member::Field { name, ty, .. } => {
                            if ty == "var" {
                                return Err(SemanticError::unknown(
                                    "گونهٔ خودکار تنها برای متغیرهای محلی مجاز است",
                                ));
                            }
                            if !member_names.insert(name.as_str()) {
                                return Err(SemanticError::unknown(format!(
                                    "عضو «{name}» در این رده تکرار شده است"
                                )));
                            }
                        }
                        Member::Method(function) => {
                            if function.return_type == "var"
                                || function.parameters.iter().any(|p| p.ty == "var")
                            {
                                return Err(SemanticError::at(
                                    "گونهٔ خودکار در ورودی یا نتیجهٔ روش مجاز نیست",
                                    function.line,
                                    function.column,
                                ));
                            }
                            if !method_names.contains(function.name.as_str()) {
                                if !member_names.insert(function.name.as_str()) {
                                    return Err(SemanticError::at(
                                        format!(
                                            "نام روش «{}» با عضو دیگری تداخل دارد",
                                            function.name
                                        ),
                                        function.line,
                                        function.column,
                                    ));
                                }
                                method_names.insert(function.name.as_str());
                            }
                            let signature = (
                                function.name.as_str(),
                                function
                                    .parameters
                                    .iter()
                                    .map(|p| p.ty.as_str())
                                    .collect::<Vec<_>>(),
                            );
                            if !method_signatures.insert(signature) {
                                return Err(SemanticError::at(
                                    format!(
                                        "سربار روش «{}» با همین گونه‌های ورودی تکراری است",
                                        function.name
                                    ),
                                    function.line,
                                    function.column,
                                ));
                            }
                            validate_function(function)?;
                        }
                        Member::Property { name, ty, .. } => {
                            if ty == "var" {
                                return Err(SemanticError::unknown(
                                    "ویژگی باید گونهٔ آشکار داشته باشد",
                                ));
                            }
                            if !member_names.insert(name.as_str()) {
                                return Err(SemanticError::unknown(format!(
                                    "نام ویژگی «{name}» در رده تکرار شده است"
                                )));
                            }
                        }
                        Member::Constructor { parameters, body } => {
                            let signature =
                                parameters.iter().map(|p| p.ty.as_str()).collect::<Vec<_>>();
                            if !constructor_signatures.insert(signature) {
                                return Err(SemanticError::unknown(
                                    "سازنده‌ای با همین گونه‌های ورودی تکراری است",
                                ));
                            }
                            if parameters.iter().any(|p| p.ty == "var") {
                                return Err(SemanticError::unknown(
                                    "گونهٔ خودکار در ورودی سازنده مجاز نیست",
                                ));
                            }
                            let constructor = Function {
                                name: "سازنده".into(),
                                return_type: "void".into(),
                                parameters: parameters.clone(),
                                body: body.clone(),
                                line: 1,
                                column: 1,
                                is_static: false,
                            };
                            validate_function(&constructor)?;
                        }
                    }
                }
            }
            Item::Function(function) => {
                if function.return_type == "var"
                    || function.parameters.iter().any(|p| p.ty == "var")
                {
                    return Err(SemanticError::at(
                        "گونهٔ خودکار در تابع سراسری مجاز نیست",
                        function.line,
                        function.column,
                    ));
                }
                let signature = function
                    .parameters
                    .iter()
                    .map(|p| p.ty.as_str())
                    .collect::<Vec<_>>();
                if !functions
                    .entry(function.name.as_str())
                    .or_default()
                    .insert(signature)
                {
                    return Err(SemanticError::at(
                        format!(
                            "سربار تابع «{}» با همین گونه‌های ورودی تکراری است",
                            function.name
                        ),
                        function.line,
                        function.column,
                    ));
                }
                validate_function(function)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{lexer::lex, parser::Parser};
    use super::validate;

    #[test]
    fn rejects_duplicate_class_members() {
        let source = "رده بازیکن { عدد جان; عدد جان; }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_err());
    }

    #[test]
    fn accepts_overloaded_functions_and_methods() {
        let source = "عدد گزینش(عدد مقدار) { بازگردان مقدار؛ } رشته گزینش(رشته مقدار) { بازگردان مقدار؛ } رده ابزار { عدد تبدیل(عدد مقدار) { بازگردان مقدار؛ } رشته تبدیل(رشته مقدار) { بازگردان مقدار؛ } ابزار(عدد مقدار) {} ابزار(رشته مقدار) {} }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_ok());
    }

    #[test]
    fn rejects_duplicate_overload_signatures() {
        let source = "عدد گزینش(عدد مقدار) { بازگردان مقدار؛ } عدد گزینش(عدد دیگر) { بازگردان دیگر؛ }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_err());
    }

    #[test]
    fn rejects_duplicate_local_variables_with_statement_locations() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار = ۱؛ عدد شمار = ۲؛ } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_err());
    }

    #[test]
    fn reports_duplicate_local_at_the_second_declaration() {
        let source = "رده برنامه {\n  تهی آغاز() {\n    عدد شمار = ۱؛\n    عدد شمار = ۲؛\n  }\n}";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        let error = validate(&program).unwrap_err();
        assert_eq!((error.line, error.column), (4, 5));
    }

    #[test]
    fn reports_loop_control_at_its_source_location() {
        let source = "رده برنامه {\n  تهی آغاز() {\n    بشکن؛\n  }\n}";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        let error = validate(&program).unwrap_err();
        assert_eq!((error.line, error.column), (3, 5));
    }

    #[test]
    fn rejects_local_declaration_that_reuses_a_parameter_name() {
        let source = "عدد جمع(عدد مقدار) { عدد مقدار = ۲؛ بازگردان مقدار؛ }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        let error = validate(&program).unwrap_err();
        assert!(error.message.contains("محدودهٔ تابع"));
    }

    #[test]
    fn allows_parameter_name_reuse_in_a_nested_scope() {
        let source = "عدد جمع(عدد مقدار) { { عدد مقدار = ۲؛ } بازگردان مقدار؛ }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_ok());
    }

    #[test]
    fn rejects_duplicate_parameters() {
        let source = "رده بازیکن { تهی جابه‌جا(عدد مقدار, عدد مقدار) {} }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_err());
    }

    #[test]
    fn rejects_loop_control_outside_a_loop() {
        let source = "رده برنامه { تهی آغاز() { بشکن; } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_err());
    }

    #[test]
    fn accepts_loop_control_inside_a_persian_loop() {
        let source = "رده برنامه { تهی آغاز() { تاوقتی (درست) { ادامه; بشکن; } } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_ok());
    }

    #[test]
    fn accepts_persian_struct_and_interface() {
        let source = "ساختار جایگاه { عدد ایکس; } پیمان حرکت { تهی جابه‌جا(عدد مقدار); }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_ok());
    }

    #[test]
    fn accepts_valid_persian_class() {
        let source = "رده برنامه { ایستا تهی آغاز() { عدد شمار = ۱; چاپ(شمار); } }";
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        assert!(validate(&program).is_ok());
    }
}
