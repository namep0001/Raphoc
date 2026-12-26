use std::collections::HashSet;
use crate::parser::{Function, Item, Member, Program, Statement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticError {
    pub message: String,
}

fn validate_function(function: &Function) -> Result<(), SemanticError> {
    let mut parameters = HashSet::new();
    for parameter in &function.parameters {
        if !parameters.insert(parameter.name.as_str()) {
            return Err(SemanticError { message: format!("نام ورودی «{}» بیش از یک بار آمده است", parameter.name) });
        }
    }
    validate_statements(&function.body, function.return_type == "void", 0)
}

fn validate_statements(statements: &[Statement], is_void: bool, loop_depth: usize) -> Result<(), SemanticError> {
    let mut locals = HashSet::new();
    for statement in statements {
        match statement {
            Statement::Variable { name, .. } => {
                if !locals.insert(name.as_str()) {
                    return Err(SemanticError { message: format!("نام متغیر «{name}» در این بخش تکرار شده است") });
                }
            }
            Statement::Return(value) => validate_return(value, is_void)?,
            Statement::Block(inner) => validate_statements(inner, is_void, loop_depth)?,
            Statement::If { then_branch, else_branch, .. } => {
                validate_statement(then_branch, is_void, loop_depth)?;
                if let Some(branch) = else_branch { validate_statement(branch, is_void, loop_depth)?; }
            }
            Statement::While { body, .. } => validate_statement(body, is_void, loop_depth + 1)?,
            Statement::For { initializer, body, .. } => {
                if let Some(initializer) = initializer { validate_statement(initializer, is_void, loop_depth)?; }
                validate_statement(body, is_void, loop_depth + 1)?;
            }
            Statement::Break | Statement::Continue if loop_depth == 0 => {
                return Err(SemanticError { message: "دستور شکستن یا ادامه دادن تنها درون حلقه مجاز است".into() });
            }
            Statement::Break | Statement::Continue | Statement::Expression(_) => {}
        }
    }
    Ok(())
}

fn validate_return(value: &Option<crate::parser::Expr>, is_void: bool) -> Result<(), SemanticError> {
    if is_void && value.is_some() {
        Err(SemanticError { message: "تابع بی‌بازگشت نمی‌تواند مقداری بازگرداند".into() })
    } else if !is_void && value.is_none() {
        Err(SemanticError { message: "این تابع باید مقداری بازگرداند".into() })
    } else {
        Ok(())
    }
}

fn validate_statement(statement: &Statement, is_void: bool, loop_depth: usize) -> Result<(), SemanticError> {
    match statement {
        Statement::Block(inner) => validate_statements(inner, is_void, loop_depth),
        Statement::Return(value) => validate_return(value, is_void),
        Statement::If { then_branch, else_branch, .. } => {
            validate_statement(then_branch, is_void, loop_depth)?;
            if let Some(branch) = else_branch { validate_statement(branch, is_void, loop_depth)?; }
            Ok(())
        }
        Statement::While { body, .. } => validate_statement(body, is_void, loop_depth + 1),
        Statement::For { initializer, body, .. } => {
            if let Some(initializer) = initializer { validate_statement(initializer, is_void, loop_depth)?; }
            validate_statement(body, is_void, loop_depth + 1)
        }
        Statement::Break | Statement::Continue if loop_depth == 0 => {
            Err(SemanticError { message: "دستور شکستن یا ادامه دادن تنها درون حلقه مجاز است".into() })
        }
        Statement::Break | Statement::Continue | Statement::Variable { .. } | Statement::Expression(_) => Ok(()),
    }
}

pub fn validate(program: &Program) -> Result<(), SemanticError> {
    let mut imports = HashSet::new();
    let mut classes = HashSet::new();
    let mut functions = HashSet::new();
    for item in &program.items {
        match item {
            Item::Import(path) => {
                if !imports.insert(path.as_str()) {
                    return Err(SemanticError { message: format!("فضای نام «{path}» دوبار وارد شده است") });
                }
            }
            Item::Class { name, members, .. }
            | Item::Struct { name, members }
            | Item::Interface { name, members } => {
                if !classes.insert(name.as_str()) {
                    return Err(SemanticError { message: format!("ردهٔ «{name}» دوبار تعریف شده است") });
                }
                let mut member_names = HashSet::new();
                for member in members {
                    match member {
                        Member::Field { name, ty, .. } => {
                            if ty == "var" { return Err(SemanticError { message: "گونهٔ خودکار تنها برای متغیرهای محلی مجاز است".into() }); }
                            if !member_names.insert(name.as_str()) {
                                return Err(SemanticError { message: format!("عضو «{name}» در این رده تکرار شده است") });
                            }
                        }
                        Member::Method(function) => {
                            if function.return_type == "var" || function.parameters.iter().any(|p| p.ty == "var") {
                                return Err(SemanticError { message: "گونهٔ خودکار در ورودی یا نتیجهٔ روش مجاز نیست".into() });
                            }
                            if !member_names.insert(function.name.as_str()) {
                                return Err(SemanticError { message: format!("نام روش «{}» در رده تکرار شده است", function.name) });
                            }
                            validate_function(function)?;
                        }
                        Member::Property { name, ty, .. } => {
                            if ty == "var" { return Err(SemanticError { message: "ویژگی باید گونهٔ آشکار داشته باشد".into() }); }
                            if !member_names.insert(name.as_str()) {
                                return Err(SemanticError { message: format!("نام ویژگی «{name}» در رده تکرار شده است") });
                            }
                        }
                        Member::Constructor { parameters, body } => {
                            if parameters.iter().any(|p| p.ty == "var") {
                                return Err(SemanticError { message: "گونهٔ خودکار در ورودی سازنده مجاز نیست".into() });
                            }
                            let constructor = Function {
                                name: "سازنده".into(),
                                return_type: "void".into(),
                                parameters: parameters.clone(),
                                body: body.clone(),
                            };
                            validate_function(&constructor)?;
                        }
                    }
                }
            }
            Item::Function(function) => {
                if function.return_type == "var" || function.parameters.iter().any(|p| p.ty == "var") {
                    return Err(SemanticError { message: "گونهٔ خودکار در تابع سراسری مجاز نیست".into() });
                }
                if !functions.insert(function.name.as_str()) {
                    return Err(SemanticError { message: format!("تابع «{}» دوبار تعریف شده است", function.name) });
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
