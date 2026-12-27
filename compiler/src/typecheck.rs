use std::collections::HashMap;
use crate::parser::{Expr, Function, Item, Member, Program, Statement};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Type {
    Int,
    Float,
    Double,
    String,
    Character,
    Boolean,
    Void,
    Null,
    Named(String),
    Array(Box<Type>),
    Unknown,
}

#[derive(Debug, Clone)]
struct MethodInfo {
    return_type: Type,
    parameters: Vec<Type>,
}

#[derive(Debug, Clone, Default)]
struct ClassInfo {
    fields: HashMap<String, Type>,
    methods: HashMap<String, MethodInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeError {
    pub message: String,
}

struct Context<'a> {
    class_name: &'a str,
    classes: &'a HashMap<String, ClassInfo>,
    functions: &'a HashMap<String, MethodInfo>,
    fields: &'a HashMap<String, Type>,
    methods: &'a HashMap<String, MethodInfo>,
    scopes: Vec<HashMap<String, Type>>,
    expected_return: Type,
    allow_unresolved_external: bool,
}

impl<'a> Context<'a> {
    fn new(
        class_name: &'a str,
        classes: &'a HashMap<String, ClassInfo>,
        functions: &'a HashMap<String, MethodInfo>,
        info: &'a ClassInfo,
        expected_return: Type,
    ) -> Self {
        Self {
            class_name,
            classes,
            functions,
            fields: &info.fields,
            methods: &info.methods,
            scopes: vec![HashMap::new()],
            expected_return,
            allow_unresolved_external: true,
        }
    }

    fn push_scope(&mut self) { self.scopes.push(HashMap::new()); }
    fn pop_scope(&mut self) { self.scopes.pop(); }

    fn declare(&mut self, name: &str, ty: Type) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), ty);
        }
    }

    fn lookup(&self, name: &str) -> Type {
        for scope in self.scopes.iter().rev() {
            if let Some(ty) = scope.get(name) { return ty.clone(); }
        }
        self.fields.get(name).cloned().unwrap_or(Type::Unknown)
    }
}

fn type_from_name(name: &str) -> Type {
    match name {
        "int" | "عدد" => Type::Int,
        "float" | "اعشاری" => Type::Float,
        "double" | "دوریز" => Type::Double,
        "string" | "رشته" => Type::String,
        "char" | "نویسه" => Type::Character,
        "bool" | "درست‌نما" => Type::Boolean,
        "void" | "تهی" => Type::Void,
        "var" | "خودکار" => Type::Unknown,
        other => Type::Named(other.to_string()),
    }
}

fn validate_declared_type(name: &str, classes: &HashMap<String, ClassInfo>, allow_void: bool) -> Result<(), TypeError> {
    let builtin = matches!(name, "int" | "عدد" | "float" | "اعشاری" | "double" | "دوریز" |
        "string" | "رشته" | "char" | "نویسه" | "bool" | "درست‌نما");
    if name == "void" || name == "تهی" {
        return if allow_void { Ok(()) } else {
            Err(type_error("گونهٔ تهی در این جایگاه مجاز نیست"))
        };
    }
    if builtin || classes.contains_key(name) {
        Ok(())
    } else {
        Err(type_error(format!("گونهٔ «{name}» تعریف نشده است")))
    }
}

fn numeric(ty: &Type) -> bool {
    matches!(ty, Type::Int | Type::Float | Type::Double | Type::Unknown)
}

fn compatible(target: &Type, value: &Type) -> bool {
    if *target == Type::Unknown || *value == Type::Unknown || target == value { return true; }
    match (target, value) {
        (Type::Double, Type::Int | Type::Float) => true,
        (Type::Float, Type::Int) => true,
        (Type::Named(_), Type::Null) | (Type::Array(_), Type::Null) | (Type::String, Type::Null) => true,
        (Type::Array(a), Type::Array(b)) => compatible(a, b),
        _ => false,
    }
}

fn promoted(left: &Type, right: &Type) -> Type {
    if left == &Type::Double || right == &Type::Double { Type::Double }
    else if left == &Type::Float || right == &Type::Float { Type::Float }
    else if left == &Type::Int && right == &Type::Int { Type::Int }
    else { Type::Unknown }
}

fn number_type(value: &str) -> Type {
    let normalized: String = value.chars().map(|c| match c {
        '۰'..='۹' => char::from_u32('0' as u32 + (c as u32 - '۰' as u32)).unwrap_or(c),
        '٠'..='٩' => char::from_u32('0' as u32 + (c as u32 - '٠' as u32)).unwrap_or(c),
        '٫' => '.',
        other => other,
    }).collect();
    let lower = normalized.to_ascii_lowercase();
    if lower.ends_with('d') { Type::Double }
    else if lower.ends_with('f') { Type::Float }
    else if lower.contains('.') || lower.contains('e') { Type::Float }
    else { Type::Int }
}

fn type_error(message: impl Into<String>) -> TypeError {
    TypeError { message: message.into() }
}

fn is_assignable(expression: &Expr) -> bool {
    match expression {
        Expr::Name(_) | Expr::Member { .. } | Expr::Index { .. } => true,
        Expr::Group(inner) => is_assignable(inner),
        _ => false,
    }
}

fn infer(expression: &Expr, context: &mut Context<'_>) -> Result<Type, TypeError> {
    match expression {
        Expr::Name(name) => {
            let ty = context.lookup(name);
            if ty == Type::Unknown && !context.allow_unresolved_external {
                Err(type_error(format!("شناسهٔ «{name}» تعریف نشده است")))
            } else { Ok(ty) }
        },
        Expr::Number(value) => Ok(number_type(value)),
        Expr::String(_) => Ok(Type::String),
        Expr::Character(_) => Ok(Type::Character),
        Expr::Boolean(_) => Ok(Type::Boolean),
        Expr::Null => Ok(Type::Null),
        Expr::This => Ok(Type::Named(context.class_name.to_string())),
        Expr::New { ty, arguments } => {
            let info = context.classes.get(ty)
                .ok_or_else(|| type_error(format!("رده یا ساختار «{ty}» شناخته‌شده نیست")))?;
            if let Some(constructor) = info.methods.get(ty).cloned() {
                check_arguments(&constructor.parameters, arguments, context)?;
            } else if !arguments.is_empty() {
                return Err(type_error(format!("سازندهٔ «{ty}» ورودی نمی‌پذیرد")));
            }
            Ok(Type::Named(ty.clone()))
        }
        Expr::Unary { operator, operand } => {
            let operand_type = infer(operand, context)?;
            match operator.as_str() {
                "!" if operand_type == Type::Boolean || operand_type == Type::Unknown => Ok(Type::Boolean),
                "+" | "-" if numeric(&operand_type) => Ok(operand_type),
                "!" => Err(type_error("عملگر نقیض به مقدار درست‌نما نیاز دارد")),
                _ => Err(type_error("عملگر یکانی با این گونه سازگار نیست")),
            }
        }
        Expr::Binary { left, operator, right } => {
            let left_type = infer(left, context)?;
            let right_type = infer(right, context)?;
            match operator.as_str() {
                "=" | "+=" | "-=" | "*=" | "/=" => {
                    if !is_assignable(left) {
                        return Err(type_error("سمت چپ انتساب باید یک متغیر، ویژگی یا خانهٔ آرایه باشد"));
                    }
                    if !compatible(&left_type, &right_type) {
                        return Err(type_error(format!("نمی‌توان مقدار {:?} را به {:?} نسبت داد", right_type, left_type)));
                    }
                    if operator != "=" && !numeric(&left_type) && !(operator == "+=" && left_type == Type::String) {
                        return Err(type_error("این عملگر انتساب برای این گونه‌ها معتبر نیست"));
                    }
                    Ok(left_type)
                }
                "+" if left_type == Type::String && right_type == Type::String => Ok(Type::String),
                "+" | "-" | "*" | "/" | "%" if numeric(&left_type) && numeric(&right_type) => Ok(promoted(&left_type, &right_type)),
                "<" | ">" | "<=" | ">=" if numeric(&left_type) && numeric(&right_type) => Ok(Type::Boolean),
                "==" | "!=" if compatible(&left_type, &right_type) || compatible(&right_type, &left_type) => Ok(Type::Boolean),
                "&&" | "||" if left_type == Type::Boolean && right_type == Type::Boolean => Ok(Type::Boolean),
                "+" | "-" | "*" | "/" | "%" => Err(type_error("عمل ریاضی به مقدارهای عددی سازگار نیاز دارد")),
                "&&" | "||" => Err(type_error("عملگر منطقی به دو مقدار درست‌نما نیاز دارد")),
                _ => Ok(Type::Unknown),
            }
        }
        Expr::Member { object, name } => {
            let object_type = infer(object, context)?;
            if let Type::Named(class_name) = object_type {
                if let Some(info) = context.classes.get(&class_name) {
                    return info.fields.get(name).cloned()
                        .ok_or_else(|| type_error(format!("ویژگی «{name}» در ردهٔ «{class_name}» تعریف نشده است")));
                }
            }
            Ok(Type::Unknown)
        }
        Expr::Call { callee, arguments } => {
            let method = match callee.as_ref() {
                Expr::Name(name) => context.methods.get(name).or_else(|| context.functions.get(name)).cloned(),
                Expr::Member { object, name } => {
                    match infer(object, context)? {
                        Type::Named(class_name) => context.classes.get(&class_name).and_then(|info| info.methods.get(name)).cloned(),
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(method) = method {
                check_arguments(&method.parameters, arguments, context)?;
                Ok(method.return_type)
            } else if matches!(callee.as_ref(), Expr::Name(name) if matches!(name.as_str(), "Print" | "print" | "println" | "چاپ")) {
                for argument in arguments { let _ = infer(argument, context)?; }
                Ok(Type::Void)
            } else if !context.allow_unresolved_external {
                let name = match callee.as_ref() {
                    Expr::Name(name) => name.clone(),
                    Expr::Member { name, .. } => name.clone(),
                    _ => "فراخوانی".into(),
                };
                Err(type_error(format!("تابع یا روش «{name}» تعریف نشده است")))
            } else {
                for argument in arguments { let _ = infer(argument, context)?; }
                Ok(Type::Unknown)
            }
        }
        Expr::Group(inner) => infer(inner, context),
        Expr::Array(values) => {
            let mut element_type = Type::Unknown;
            for value in values {
                let current = infer(value, context)?;
                if element_type == Type::Unknown {
                    element_type = current;
                } else if compatible(&element_type, &current) {
                    // Keep the existing element type when the new value widens into it.
                } else if compatible(&current, &element_type) {
                    // Widen the inferred element type to accommodate the previous values.
                    element_type = current;
                } else {
                    return Err(type_error("همهٔ خانه‌های آرایه باید گونه‌های سازگار داشته باشند"));
                }
            }
            Ok(Type::Array(Box::new(element_type)))
        }
        Expr::Index { target, index } => {
            let target_type = infer(target, context)?;
            let index_type = infer(index, context)?;
            if index_type != Type::Int && index_type != Type::Unknown {
                return Err(type_error("نمایهٔ آرایه باید عدد صحیح باشد"));
            }
            if let Type::Array(element) = target_type { Ok(*element) } else { Ok(Type::Unknown) }
        }
    }
}

fn check_arguments(parameters: &[Type], arguments: &[Expr], context: &mut Context<'_>) -> Result<(), TypeError> {
    if parameters.len() != arguments.len() {
        return Err(type_error(format!("شمار ورودی‌ها درست نیست؛ {} ورودی لازم است", parameters.len())));
    }
    for (expected, argument) in parameters.iter().zip(arguments) {
        let actual = infer(argument, context)?;
        if !compatible(expected, &actual) {
            return Err(type_error(format!("گونهٔ ورودی {:?} با گونهٔ لازم {:?} سازگار نیست", actual, expected)));
        }
    }
    Ok(())
}

fn guarantees_return(statement: &Statement) -> bool {
    match statement {
        Statement::Return(_) => true,
        Statement::Block(statements) => statements.iter().any(guarantees_return),
        Statement::If { then_branch, else_branch: Some(else_branch), .. } => {
            guarantees_return(then_branch) && guarantees_return(else_branch)
        }
        _ => false,
    }
}

fn check_return_coverage(
    name: &str,
    return_type: &Type,
    statements: &[Statement],
) -> Result<(), TypeError> {
    if *return_type != Type::Void
        && !statements.iter().any(guarantees_return)
    {
        return Err(type_error(format!(
            "تابع «{name}» از گونهٔ {:?} باید در همهٔ مسیرها مقداری بازگرداند",
            return_type
        )));
    }
    Ok(())
}

fn check_statements(statements: &[Statement], context: &mut Context<'_>) -> Result<(), TypeError> {
    for statement in statements {
        match statement {
            Statement::Block(inner) => {
                context.push_scope();
                check_statements(inner, context)?;
                context.pop_scope();
            }
            Statement::Return(value) => {
                let actual = if let Some(value) = value { infer(value, context)? } else { Type::Void };
                if !compatible(&context.expected_return, &actual) {
                    return Err(type_error(format!("تابع باید {:?} بازگرداند، اما {:?} بازگردانده شد", context.expected_return, actual)));
                }
            }
            Statement::Variable { name, ty, initializer } => {
                let declared = if ty == "var" || ty == "خودکار" {
                    if let Some(value) = initializer {
                        infer(value, context)?
                    } else {
                        return Err(type_error(format!("متغیر خودکار «{name}» باید مقدار آغازین داشته باشد")));
                    }
                } else {
                    validate_declared_type(ty, context.classes, false)?;
                    type_from_name(ty)
                };
                if let Some(value) = initializer {
                    let actual = infer(value, context)?;
                    if !compatible(&declared, &actual) {
                        return Err(type_error(format!("مقدار آغازین متغیر «{name}» با گونهٔ آن سازگار نیست")));
                    }
                }
                context.declare(name, declared);
            }
            Statement::If { condition, then_branch, else_branch } => {
                let condition_type = infer(condition, context)?;
                if condition_type != Type::Boolean && condition_type != Type::Unknown {
                    return Err(type_error("شرط اگر باید از گونهٔ درست‌نما باشد"));
                }
                check_statement(then_branch, context)?;
                if let Some(branch) = else_branch { check_statement(branch, context)?; }
            }
            Statement::While { condition, body } => {
                let condition_type = infer(condition, context)?;
                if condition_type != Type::Boolean && condition_type != Type::Unknown {
                    return Err(type_error("شرط حلقه باید از گونهٔ درست‌نما باشد"));
                }
                check_statement(body, context)?;
            }
            Statement::For { initializer, condition, increment, body } => {
                context.push_scope();
                if let Some(initializer) = initializer { check_statement(initializer, context)?; }
                if let Some(condition) = condition {
                    let condition_type = infer(condition, context)?;
                    if condition_type != Type::Boolean && condition_type != Type::Unknown {
                        return Err(type_error("شرط حلقه باید از گونهٔ درست‌نما باشد"));
                    }
                }
                if let Some(increment) = increment { let _ = infer(increment, context)?; }
                check_statement(body, context)?;
                context.pop_scope();
            }
            Statement::Break | Statement::Continue => {}
            Statement::Expression(expression) => { let _ = infer(expression, context)?; }
        }
    }
    Ok(())
}

fn check_statement(statement: &Statement, context: &mut Context<'_>) -> Result<(), TypeError> {
    check_statements(std::slice::from_ref(statement), context)
}

fn signature(function: &Function) -> MethodInfo {
    MethodInfo {
        return_type: type_from_name(&function.return_type),
        parameters: function.parameters.iter().map(|p| type_from_name(&p.ty)).collect(),
    }
}

pub fn check(program: &Program) -> Result<(), TypeError> {
    let functions: HashMap<String, MethodInfo> = program.items.iter().filter_map(|item| {
        if let Item::Function(function) = item {
            Some((function.name.clone(), signature(function)))
        } else { None }
    }).collect();
    let allow_unresolved_external = program.items.iter().any(|item| matches!(item, Item::Import(_)));
    let mut classes = HashMap::new();
    for item in &program.items {
        match item {
            Item::Class { name, members, .. } | Item::Struct { name, members } | Item::Interface { name, members } => {
                let mut info = ClassInfo::default();
                for member in members {
                    match member {
                        Member::Field { name, ty, .. } | Member::Property { name, ty, .. } => {
                            info.fields.insert(name.clone(), type_from_name(ty));
                        }
                        Member::Method(function) => { info.methods.insert(function.name.clone(), signature(function)); }
                        Member::Constructor { parameters, .. } => {
                            info.methods.insert(name.clone(), MethodInfo {
                                return_type: Type::Void,
                                parameters: parameters.iter().map(|p| type_from_name(&p.ty)).collect(),
                            });
                        }
                    }
                }
                classes.insert(name.clone(), info);
            }
            _ => {}
        }
    }

    for item in &program.items {
        match item {
            Item::Class { name, members, .. } | Item::Struct { name, members } | Item::Interface { name, members } => {
                let info = classes.get(name).expect("type information was collected");
                for member in members {
                    match member {
                        Member::Field { ty, .. } | Member::Property { ty, .. } => {
                            validate_declared_type(ty, &classes, false)?;
                        }
                        Member::Method(function) => {
                            validate_declared_type(&function.return_type, &classes, true)?;
                            for parameter in &function.parameters {
                                validate_declared_type(&parameter.ty, &classes, false)?;
                            }
                        }
                        Member::Constructor { parameters, .. } => {
                            for parameter in parameters {
                                validate_declared_type(&parameter.ty, &classes, false)?;
                            }
                        }
                    }
                }
                for member in members {
                    match member {
                        Member::Field { name: field_name, ty, initializer: Some(value) } => {
                            let mut context = Context::new(name, &classes, &functions, info, Type::Void);
                            context.allow_unresolved_external = allow_unresolved_external;
                            let expected = type_from_name(ty);
                            let actual = infer(value, &mut context)?;
                            if !compatible(&expected, &actual) {
                                return Err(type_error(format!("مقدار آغازین ویژگی «{field_name}» با گونهٔ آن سازگار نیست")));
                            }
                        }
                        Member::Method(function) => {
                            validate_declared_type(&function.return_type, &classes, true)?;
                            for parameter in &function.parameters {
                                validate_declared_type(&parameter.ty, &classes, false)?;
                            }
                            let return_type = type_from_name(&function.return_type);
                            if !function.body.is_empty() {
                                check_return_coverage(&function.name, &return_type, &function.body)?;
                            }
                            let mut context = Context::new(name, &classes, &functions, info, return_type);
                            context.allow_unresolved_external = allow_unresolved_external;
                            for parameter in &function.parameters { context.declare(&parameter.name, type_from_name(&parameter.ty)); }
                            check_statements(&function.body, &mut context)?;
                        }
                        Member::Constructor { parameters, body } => {
                            let mut context = Context::new(name, &classes, &functions, info, Type::Void);
                            context.allow_unresolved_external = allow_unresolved_external;
                            for parameter in parameters {
                                validate_declared_type(&parameter.ty, &classes, false)?;
                                context.declare(&parameter.name, type_from_name(&parameter.ty));
                            }
                            check_statements(body, &mut context)?;
                        }
                        _ => {}
                    }
                }
            }
            Item::Function(function) => {
                let empty = ClassInfo::default();
                validate_declared_type(&function.return_type, &classes, true)?;
                for parameter in &function.parameters {
                    validate_declared_type(&parameter.ty, &classes, false)?;
                }
                let return_type = type_from_name(&function.return_type);
                check_return_coverage(&function.name, &return_type, &function.body)?;
                let mut context = Context::new("", &classes, &functions, &empty, return_type);
                context.allow_unresolved_external = allow_unresolved_external;
                for parameter in &function.parameters { context.declare(&parameter.name, type_from_name(&parameter.ty)); }
                check_statements(&function.body, &mut context)?;
            }
            Item::Import(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{lexer::lex, parser::Parser};
    use super::check;

    fn compile_check(source: &str) -> Result<(), super::TypeError> {
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        check(&program)
    }

    #[test]
    fn checks_top_level_function_parameter_and_return_types() {
        let valid = "همگانی عدد جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ }";
        let invalid = "همگانی رشته جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ }";
        assert!(compile_check(valid).is_ok());
        assert!(compile_check(invalid).is_err());
    }

    #[test]
    fn resolves_calls_to_top_level_functions() {
        let source = "همگانی عدد جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ } رده برنامه { تهی آغاز() { خودکار پاسخ = جمع(۱، ۲)؛ چاپ(پاسخ)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn checks_array_inference_and_indexing() {
        let source = "رده برنامه { تهی آغاز() { خودکار داده‌ها = [۱، ۲، ۳]؛ خودکار نخست = داده‌ها[۰]؛ چاپ(نخست)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn widens_mixed_numeric_array_element_type() {
        let source = "رده برنامه { تهی آغاز() { خودکار داده‌ها = [۱، ۲٫۵]؛ اعشاری مقدار = داده‌ها[۰]؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn resolves_instance_fields_and_method_calls() {
        let source = "رده حسابگر { عدد جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ } تهی آغاز() { خودکار پاسخ = جمع(۲، ۳)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn checks_constructor_arguments_and_object_creation() {
        let source = "رده بازیکن { عدد جان؛ بازیکن(عدد آغازین) { این.جان = آغازین؛ } تهی آغاز() { خودکار بازیکن_تازه = نو بازیکن(۱۰۰)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_arguments_when_class_has_no_explicit_constructor() {
        let source = "رده بازیکن { تهی آغاز() { خودکار تازه = نو بازیکن(۱)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_creation_of_unknown_type() {
        let source = "رده برنامه { تهی آغاز() { خودکار تازه = نو ناشناخته()؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn checks_current_instance_field_assignment() {
        let source = "رده بازیکن { عدد جان = ۱۰۰؛ تهی آسیب(عدد مقدار) { این.جان -= مقدار؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn supports_persian_character_type_and_literal() {
        let source = "رده برنامه { تهی آغاز() { نویسه حرف = 'الف'؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_unknown_local_types() {
        let source = "رده برنامه { تهی آغاز() { ناشناخته مقدار؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_unknown_field_and_parameter_types() {
        let field = "رده برنامه { ناشناخته مقدار؛ }";
        let parameter = "همگانی تهی اجرا(ناشناخته مقدار) {}";
        assert!(compile_check(field).is_err());
        assert!(compile_check(parameter).is_err());
    }

    #[test]
    fn rejects_void_as_a_value_type() {
        let source = "رده برنامه { تهی آغاز() { تهی مقدار؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_user_defined_types_in_declarations() {
        let source = "رده بازیکن {} رده برنامه { بازیکن هدف؛ تهی آغاز() { بازیکن مقدار = نو بازیکن()؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_assignment_to_non_storage_expressions() {
        let literal = "رده برنامه { تهی آغاز() { ۱ = ۲؛ } }";
        let call = "رده برنامه { تهی آغاز() { چاپ(۱) = ۲؛ } }";
        assert!(compile_check(literal).is_err());
        assert!(compile_check(call).is_err());
    }

    #[test]
    fn accepts_assignment_to_variables_fields_and_array_elements() {
        let source = "رده بازیکن { عدد جان؛ تهی آغاز() { جان = ۱۰۰؛ خودکار داده‌ها = [۱، ۲]؛ داده‌ها[۰] = ۳؛ این.جان = ۹۰؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_unresolved_identifiers_without_imports() {
        let source = "رده برنامه { تهی آغاز() { چاپ(مقدار_گمشده)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_unresolved_calls_without_imports() {
        let source = "رده برنامه { تهی آغاز() { اجرا_نشده()؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_unknown_members_on_known_types() {
        let source = "رده برنامه { عدد جان؛ تهی آغاز() { این.مانا = ۱؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_builtin_print_calls() {
        let source = "رده برنامه { تهی آغاز() { چاپ(۱)؛ Print(\"hello\"); } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_incompatible_persian_assignment() {
        let source = "رده برنامه { تهی آغاز() { رشته نام = ۱۲؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_persian_numeric_and_boolean_expressions() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار = ۱؛ اگر (شمار < ۳) { شمار += ۱؛ } } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn infers_local_variable_types_in_persian() {
        let source = "رده برنامه { تهی آغاز() { خودکار شمار = ۱؛ خودکار نام = \"رافوک\"؛ چاپ(شمار)؛ چاپ(نام)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_inferred_variable_without_initializer() {
        let source = "رده برنامه { تهی آغاز() { خودکار شمار؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_non_void_function_without_a_guaranteed_return() {
        let source = "همگانی عدد پاسخ(عدد ورودی) { اگر (ورودی > ۰) { بازگردان ۱؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_non_void_function_when_both_branches_return() {
        let source = "همگانی عدد پاسخ(عدد ورودی) { اگر (ورودی > ۰) { بازگردان ۱؛ } وگرنه { بازگردان ۰؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_void_function_without_return_value() {
        let source = "همگانی تهی آغاز() { چاپ(۱)؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_non_boolean_condition() {
        let source = "رده برنامه { تهی آغاز() { اگر (۱۲) { چاپ(۱)؛ } } }";
        assert!(compile_check(source).is_err());
    }
}
