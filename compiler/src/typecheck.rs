use std::collections::{HashMap, HashSet, VecDeque};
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
    is_static: bool,
}

#[derive(Debug, Clone, Default)]
struct ClassInfo {
    base: Option<String>,
    interfaces: Vec<String>,
    is_interface: bool,
    is_struct: bool,
    fields: HashMap<String, Type>,
    properties: HashMap<String, (bool, bool)>,
    methods: HashMap<String, Vec<MethodInfo>>,
}

fn lookup_field(
    classes: &HashMap<String, ClassInfo>,
    class_name: &str,
    name: &str,
    visited: &mut HashSet<String>,
) -> Option<Type> {
    if !visited.insert(class_name.to_string()) { return None; }
    let info = classes.get(class_name)?;
    info.fields.get(name).cloned().or_else(|| {
        info.base.as_deref().and_then(|base| lookup_field(classes, base, name, visited))
    })
}

fn lookup_property_access(
    classes: &HashMap<String, ClassInfo>,
    class_name: &str,
    name: &str,
    visited: &mut HashSet<String>,
) -> Option<(bool, bool)> {
    if !visited.insert(class_name.to_string()) { return None; }
    let info = classes.get(class_name)?;
    info.properties.get(name).copied().or_else(|| {
        info.base.as_deref().and_then(|base| lookup_property_access(classes, base, name, visited))
    })
}

fn lookup_method(
    classes: &HashMap<String, ClassInfo>,
    class_name: &str,
    name: &str,
    visited: &mut HashSet<String>,
) -> Option<Vec<MethodInfo>> {
    if !visited.insert(class_name.to_string()) { return None; }
    let info = classes.get(class_name)?;
    let mut methods = info.methods.get(name).cloned().unwrap_or_default();
    if let Some(base) = info.base.as_deref() {
        if let Some(inherited) = lookup_method(classes, base, name, visited) {
            for candidate in inherited {
                if !methods.iter().any(|local| local.parameters == candidate.parameters) {
                    methods.push(candidate);
                }
            }
        }
    }
    if methods.is_empty() { None } else { Some(methods) }
}

fn validate_struct_layouts(classes: &HashMap<String, ClassInfo>) -> Result<(), TypeError> {
    fn visit(
        name: &str,
        classes: &HashMap<String, ClassInfo>,
        visiting: &mut HashSet<String>,
        visited: &mut HashSet<String>,
    ) -> Result<(), TypeError> {
        if visited.contains(name) { return Ok(()); }
        if !visiting.insert(name.to_string()) {
            return Err(type_error(format!(
                "ساختار «{name}» دارای چرخهٔ بازگشتی در فیلدهای مقداری است؛ از آرایه یا رده برای شکستن چرخه استفاده کنید"
            )));
        }
        if let Some(info) = classes.get(name) {
            for field_type in info.fields.values() {
                if let Type::Named(nested) = field_type {
                    if classes.get(nested).is_some_and(|candidate| candidate.is_struct) {
                        visit(nested, classes, visiting, visited)?;
                    }
                }
            }
        }
        visiting.remove(name);
        visited.insert(name.to_string());
        Ok(())
    }

    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    for (name, info) in classes {
        if info.is_struct { visit(name, classes, &mut visiting, &mut visited)?; }
    }
    Ok(())
}

fn validate_inheritance(classes: &HashMap<String, ClassInfo>, allow_external: bool) -> Result<(), TypeError> {
    for (name, info) in classes {
        if let Some(base) = &info.base {
            if !classes.contains_key(base) && !allow_external {
                return Err(type_error(format!("ردهٔ پایهٔ «{base}» برای «{name}» تعریف نشده است")));
            }
        }
        for interface in &info.interfaces {
            if !classes.contains_key(interface) && !allow_external {
                return Err(type_error(format!("پیمان «{interface}» برای «{name}» تعریف نشده است")));
            }
        }
    }

    fn visit(
        name: &str,
        classes: &HashMap<String, ClassInfo>,
        visiting: &mut HashSet<String>,
        visited: &mut HashSet<String>,
    ) -> Result<(), TypeError> {
        if visited.contains(name) { return Ok(()); }
        if !visiting.insert(name.to_string()) {
            return Err(type_error(format!("چرخهٔ ارث‌بری در ردهٔ «{name}» پیدا شد")));
        }
        if let Some(info) = classes.get(name) {
            if let Some(base) = info.base.as_deref() {
                if classes.contains_key(base) { visit(base, classes, visiting, visited)?; }
            }
            for interface in &info.interfaces {
                if classes.contains_key(interface) { visit(interface, classes, visiting, visited)?; }
            }
        }
        visiting.remove(name);
        visited.insert(name.to_string());
        Ok(())
    }

    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    for name in classes.keys() {
        visit(name, classes, &mut visiting, &mut visited)?;
    }

    for (derived_name, info) in classes {
        if info.is_interface {
            if let Some(base_name) = info.base.as_deref() {
                if classes.get(base_name).is_some_and(|base| !base.is_interface) {
                    return Err(type_error(format!(
                        "پیمان «{derived_name}» تنها می‌تواند از پیمان دیگری گسترش یابد"
                    )));
                }
            }
            if !info.interfaces.is_empty() {
                return Err(type_error(format!("پیمان «{derived_name}» باید از نحو ارث‌بری پیمان استفاده کند")));
            }
            continue;
        }

        if let Some(base_name) = info.base.as_deref() {
            if let Some(base) = classes.get(base_name) {
                if !base.is_interface {
                    if let Some(constructors) = base.methods.get(base_name) {
                        if !constructors.iter().any(|constructor| constructor.parameters.is_empty()) {
                            return Err(type_error(format!(
                                "ردهٔ «{derived_name}» نمی‌تواند از «{base_name}» ارث ببرد: سازندهٔ پایه ورودی می‌خواهد و فراخوانی سازندهٔ پایه با ورودی هنوز پشتیبانی نمی‌شود"
                            )));
                        }
                    }
                }
            }
        }
        for interface_name in &info.interfaces {
            if let Some(interface) = classes.get(interface_name) {
                if !interface.is_interface {
                    return Err(type_error(format!(
                        "ردهٔ «{derived_name}» تنها می‌تواند پیمان پیاده‌سازی کند، اما «{interface_name}» یک رده است"
                    )));
                }
            }
        }
    }
    Ok(())
}

fn validate_interface_implementations(classes: &HashMap<String, ClassInfo>) -> Result<(), TypeError> {
    for (class_name, class_info) in classes {
        if class_info.is_interface { continue; }

        let mut interface_names = HashSet::new();
        let mut pending = Vec::new();
        let mut class_chain = Some(class_name.as_str());
        let mut visited_classes = HashSet::new();
        while let Some(current_class) = class_chain {
            if !visited_classes.insert(current_class.to_string()) { break; }
            let Some(current_info) = classes.get(current_class) else { break; };
            pending.extend(current_info.interfaces.iter().cloned());
            if let Some(base) = current_info.base.as_deref() {
                if classes.get(base).is_some_and(|info| info.is_interface) {
                    pending.push(base.to_string());
                    class_chain = None;
                } else {
                    class_chain = Some(base);
                }
            } else {
                class_chain = None;
            }
        }

        while let Some(current) = pending.pop() {
            if !interface_names.insert(current.clone()) { continue; }
            if let Some(parent) = classes.get(&current).and_then(|info| info.base.as_ref()) {
                pending.push(parent.clone());
            }
        }

        for current_interface in interface_names {
            let Some(contract) = classes.get(&current_interface) else { continue; };
            for (method_name, required_overloads) in &contract.methods {
                for required in required_overloads {
                    let mut implementation = None;
                    let mut implementation_class = Some(class_name.as_str());
                    let mut seen = HashSet::new();
                    while let Some(current_class) = implementation_class {
                        if !seen.insert(current_class.to_string()) { break; }
                        let Some(current_info) = classes.get(current_class) else { break; };
                        implementation = current_info.methods.get(method_name)
                            .and_then(|overloads| overloads.iter().find(|candidate| candidate.parameters == required.parameters));
                        if implementation.is_some() { break; }
                        implementation_class = current_info.base.as_deref().filter(|base| {
                            classes.get(*base).is_some_and(|base_info| !base_info.is_interface)
                        });
                    }
                    let Some(implementation) = implementation else {
                        return Err(type_error(format!(
                            "ردهٔ «{class_name}» روش «{method_name}» با امضای پیمان «{current_interface}» را پیاده‌سازی نکرده است"
                        )));
                    };
                    let compatible_return = match (&required.return_type, &implementation.return_type) {
                        (expected, actual) if expected == actual => true,
                        (Type::Named(expected), Type::Named(actual)) => is_subtype(actual, expected, classes),
                        _ => false,
                    };
                    if required.is_static || implementation.is_static || !compatible_return {
                        return Err(type_error(format!(
                            "پیاده‌سازی روش «{method_name}» در ردهٔ «{class_name}» با قرارداد پیمان «{current_interface}» سازگار نیست"
                        )));
                    }
                }
            }
            for (property_name, (required_get, required_set)) in &contract.properties {
                let required_type = contract.fields.get(property_name);
                let mut actual = None;
                let mut implementation_class = Some(class_name.as_str());
                let mut seen = HashSet::new();
                while let Some(current_class) = implementation_class {
                    if !seen.insert(current_class.to_string()) { break; }
                    let Some(current_info) = classes.get(current_class) else { break; };
                    if let Some(accessors) = current_info.properties.get(property_name) {
                        actual = Some((*accessors, current_info.fields.get(property_name)));
                        break;
                    }
                    implementation_class = current_info.base.as_deref().filter(|base| {
                        classes.get(*base).is_some_and(|base_info| !base_info.is_interface)
                    });
                }
                let Some(((actual_get, actual_set), actual_type)) = actual else {
                    return Err(type_error(format!(
                        "ردهٔ «{class_name}» ویژگی «{property_name}» با قرارداد پیمان «{current_interface}» را پیاده‌سازی نکرده است"
                    )));
                };
                if (*required_get && !actual_get) || (*required_set && !actual_set) || required_type != actual_type {
                    return Err(type_error(format!(
                        "ویژگی «{property_name}» در ردهٔ «{class_name}» با نوع یا دسترسی‌گرهای موردنیاز پیمان «{current_interface}» سازگار نیست"
                    )));
                }
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl TypeError {
    fn at(mut self, line: usize, column: usize) -> Self {
        if self.line == 1 && self.column == 1 {
            self.line = line;
            self.column = column;
        }
        self
    }
}

struct Context<'a> {
    class_name: &'a str,
    classes: &'a HashMap<String, ClassInfo>,
    functions: &'a HashMap<String, Vec<MethodInfo>>,
    scopes: Vec<HashMap<String, Type>>,
    expected_return: Type,
    is_static: bool,
    allow_unresolved_external: bool,
    loop_depth: usize,
}

impl<'a> Context<'a> {
    fn new(
        class_name: &'a str,
        classes: &'a HashMap<String, ClassInfo>,
        functions: &'a HashMap<String, Vec<MethodInfo>>,
        expected_return: Type,
    ) -> Self {
        Self {
            class_name,
            classes,
            functions,
            scopes: vec![HashMap::new()],
            expected_return,
            is_static: false,
            allow_unresolved_external: true,
            loop_depth: 0,
        }
    }

    fn push_scope(&mut self) { self.scopes.push(HashMap::new()); }
    fn pop_scope(&mut self) { self.scopes.pop(); }

    fn declare(&mut self, name: &str, ty: Type) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), ty);
        }
    }

    fn is_local(&self, name: &str) -> bool {
        self.scopes.iter().rev().any(|scope| scope.contains_key(name))
    }

    fn lookup(&self, name: &str) -> Type {
        for scope in self.scopes.iter().rev() {
            if let Some(ty) = scope.get(name) { return ty.clone(); }
        }
        if self.is_static {
            Type::Unknown
        } else {
            lookup_field(self.classes, self.class_name, name, &mut HashSet::new()).unwrap_or(Type::Unknown)
        }
    }
}

fn type_from_name(name: &str) -> Type {
    if let Some(element) = name.strip_suffix("[]") {
        return Type::Array(Box::new(type_from_name(element)));
    }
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
    if let Some(element) = name.strip_suffix("[]") {
        return validate_declared_type(element, classes, false);
    }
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
        // Arrays are mutable reference-like values. Covariant element conversion
        // would allow writing a base value through a derived-array reference.
        (Type::Array(a), Type::Array(b)) => a == b,
        _ => false,
    }
}


fn is_subtype(derived: &str, base: &str, classes: &HashMap<String, ClassInfo>) -> bool {
    let mut pending = vec![derived.to_string()];
    let mut visited = HashSet::new();
    while let Some(name) = pending.pop() {
        if name == base { return true; }
        if !visited.insert(name.clone()) { continue; }
        if let Some(info) = classes.get(&name) {
            if let Some(parent) = &info.base { pending.push(parent.clone()); }
            pending.extend(info.interfaces.iter().cloned());
        }
    }
    false
}

fn compatible_with_classes(target: &Type, value: &Type, classes: &HashMap<String, ClassInfo>) -> bool {
    if compatible(target, value) { return true; }
    match (target, value) {
        (Type::Named(base), Type::Named(derived)) => is_subtype(derived, base, classes),
        (Type::Array(target_element), Type::Array(value_element)) => target_element == value_element,
        _ => false,
    }
}

fn validate_method_overrides(classes: &HashMap<String, ClassInfo>) -> Result<(), TypeError> {
    for (class_name, info) in classes {
        let Some(base_name) = info.base.as_deref() else { continue; };
        for (method_name, local_methods) in &info.methods {
            let Some(inherited_methods) = lookup_method(
                classes,
                base_name,
                method_name,
                &mut HashSet::new(),
            ) else { continue; };

            for local in local_methods {
                for inherited in inherited_methods.iter().filter(|candidate| candidate.parameters == local.parameters) {
                    let compatible_return = match (&inherited.return_type, &local.return_type) {
                        (base, derived) if base == derived => true,
                        (Type::Named(base), Type::Named(derived)) => is_subtype(derived, base, classes),
                        _ => false,
                    };
                    if !compatible_return {
                        return Err(type_error(format!(
                            "گونهٔ بازگشتی روش بازنویسی‌شدهٔ «{method_name}» در ردهٔ «{class_name}» با روش پایه سازگار نیست"
                        )));
                    }
                }
            }
        }
    }
    Ok(())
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
    if lower.starts_with("0x") || lower.starts_with("0b") || lower.starts_with("0o") {
        Type::Int
    } else if lower.ends_with('d') { Type::Double }
    else if lower.ends_with('f') { Type::Float }
    else if lower.contains('.') || lower.contains('e') { Type::Float }
    else { Type::Int }
}

fn unlocated(mut expression: &Expr) -> &Expr {
    while let Expr::Located { expression: inner, .. } = expression {
        expression = inner;
    }
    expression
}

fn type_error(message: impl Into<String>) -> TypeError {
    TypeError { message: message.into(), line: 1, column: 1 }
}

fn contains_empty_array_literal(expression: &Expr) -> bool {
    match expression {
        Expr::Located { expression, .. } => contains_empty_array_literal(expression),
        Expr::Array(values) => values.is_empty() || values.iter().any(contains_empty_array_literal),
        Expr::Group(inner) => contains_empty_array_literal(inner),
        _ => false,
    }
}

fn is_assignable(expression: &Expr) -> bool {
    match expression {
        Expr::Located { expression, .. } => is_assignable(expression),
        Expr::Name(_) | Expr::Member { .. } | Expr::Index { .. } => true,
        Expr::Group(inner) => is_assignable(inner),
        _ => false,
    }
}

fn property_assignment_target(
    expression: &Expr,
    context: &mut Context<'_>,
) -> Result<Option<(String, String)>, TypeError> {
    match unlocated(expression) {
        Expr::Name(name) if !context.is_local(name) => {
            if lookup_property_access(context.classes, context.class_name, name, &mut HashSet::new()).is_some() {
                Ok(Some((context.class_name.to_string(), name.clone())))
            } else {
                Ok(None)
            }
        }
        Expr::Member { object, name } => {
            if let Type::Named(class_name) = infer(object, context)? {
                if lookup_property_access(context.classes, &class_name, name, &mut HashSet::new()).is_some() {
                    return Ok(Some((class_name, name.clone())));
                }
            }
            Ok(None)
        }
        Expr::Group(inner) => property_assignment_target(inner, context),
        _ => Ok(None),
    }
}

fn infer_assignment_target(expression: &Expr, context: &mut Context<'_>) -> Result<Type, TypeError> {
    match unlocated(expression) {
        Expr::Name(name) if !context.is_local(name)
            && lookup_property_access(context.classes, context.class_name, name, &mut HashSet::new()).is_some() =>
        {
            lookup_field(context.classes, context.class_name, name, &mut HashSet::new())
                .ok_or_else(|| type_error(format!("ویژگی «{name}» تعریف نشده است")))
        }
        Expr::Member { object, name } => {
            if let Type::Named(class_name) = infer(object, context)? {
                if lookup_property_access(context.classes, &class_name, name, &mut HashSet::new()).is_some() {
                    return lookup_field(context.classes, &class_name, name, &mut HashSet::new())
                        .ok_or_else(|| type_error(format!("ویژگی «{name}» در ردهٔ «{class_name}» تعریف نشده است")));
                }
            }
            infer(expression, context)
        }
        Expr::Group(inner) => infer_assignment_target(inner, context),
        _ => infer(expression, context),
    }
}

fn infer_member_receiver(expression: &Expr, context: &mut Context<'_>) -> Result<Type, TypeError> {
    if let Expr::Name(name) = unlocated(expression) {
        if !context.is_local(name) && context.classes.contains_key(name) {
            return Ok(Type::Named(name.clone()));
        }
        if !context.is_local(name)
            && context.lookup(name) == Type::Unknown
            && context.allow_unresolved_external
        {
            // Imported static types and namespaces have no local symbol metadata yet.
            return Ok(Type::Unknown);
        }
    }
    infer(expression, context)
}

fn infer(expression: &Expr, context: &mut Context<'_>) -> Result<Type, TypeError> {
    match expression {
        Expr::Located { expression, line, column } => infer(expression, context).map_err(|error| error.at(*line, *column)),
        Expr::Name(name) => {
            if !context.is_local(name)
                && lookup_property_access(context.classes, context.class_name, name, &mut HashSet::new())
                    .is_some_and(|(has_get, _)| !has_get)
            {
                return Err(type_error(format!("ویژگی «{name}» فقط نوشتنی است و امکان خواندن ندارد")));
            }
            let ty = context.lookup(name);
            if ty == Type::Unknown {
                Err(type_error(format!("شناسهٔ «{name}» تعریف نشده است")))
            } else {
                Ok(ty)
            }
        },
        Expr::Number(value) => Ok(number_type(value)),
        Expr::String(_) => Ok(Type::String),
        Expr::Character(_) => Ok(Type::Character),
        Expr::Boolean(_) => Ok(Type::Boolean),
        Expr::Null => Ok(Type::Null),
        Expr::This => {
            if context.is_static || context.class_name.is_empty() {
                Err(type_error("ارجاع «this» فقط درون عضو نمونه‌ای یک رده مجاز است"))
            } else {
                Ok(Type::Named(context.class_name.to_string()))
            }
        },
        Expr::New { ty, arguments } => {
            let info = context.classes.get(ty)
                .ok_or_else(|| type_error(format!("رده یا ساختار «{ty}» شناخته‌شده نیست")))?;
            if info.is_interface {
                return Err(type_error(format!("پیمان «{ty}» قابل نمونه‌سازی نیست")));
            }
            if let Some(constructors) = info.methods.get(ty).cloned() {
                resolve_overload(&constructors, arguments, context)?;
            } else if !arguments.is_empty() {
                return Err(type_error(format!("سازندهٔ «{ty}» ورودی نمی‌پذیرد")));
            }
            Ok(Type::Named(ty.clone()))
        }
        Expr::Unary { operator, operand } => {
            let operand_type = infer(operand, context)?;
            match operator.as_str() {
                "++" | "--" | "post++" | "post--" => {
                    if !is_assignable(operand) {
                        return Err(type_error("عملگر افزایش یا کاهش به یک متغیر، ویژگی یا خانهٔ آرایه نیاز دارد"));
                    }
                    if !numeric(&operand_type) {
                        return Err(type_error("عملگر افزایش یا کاهش فقط برای گونه‌های عددی معتبر است"));
                    }
                    if let Some((class_name, property_name)) = property_assignment_target(operand, context)? {
                        if lookup_property_access(context.classes, &class_name, &property_name, &mut HashSet::new())
                            .is_some_and(|(_, has_set)| !has_set)
                        {
                            return Err(type_error(format!("ویژگی «{property_name}» فقط خواندنی است")));
                        }
                    }
                    Ok(operand_type)
                }
                "!" if operand_type == Type::Boolean || operand_type == Type::Unknown => Ok(Type::Boolean),
                "~" if operand_type == Type::Int => Ok(Type::Int),
                "~" if operand_type == Type::Unknown => Ok(Type::Unknown),
                "+" | "-" if numeric(&operand_type) => Ok(operand_type),
                "!" => Err(type_error("عملگر نقیض به مقدار درست‌نما نیاز دارد")),
                _ => Err(type_error("عملگر یکانی با این گونه سازگار نیست")),
            }
        }
        Expr::Conditional { condition, when_true, when_false } => {
            let condition_type = infer(condition, context)?;
            if condition_type != Type::Boolean && condition_type != Type::Unknown {
                return Err(type_error("شرط عبارت گزینشی باید از گونهٔ درست‌نما باشد"));
            }
            let true_type = infer(when_true, context)?;
            let false_type = infer(when_false, context)?;
            if true_type == false_type || compatible_with_classes(&true_type, &false_type, context.classes) {
                Ok(true_type)
            } else if compatible_with_classes(&false_type, &true_type, context.classes) {
                Ok(false_type)
            } else if numeric(&true_type) && numeric(&false_type) {
                Ok(if true_type == Type::Double || false_type == Type::Double {
                    Type::Double
                } else if true_type == Type::Float || false_type == Type::Float {
                    Type::Float
                } else { Type::Int })
            } else {
                Err(type_error("گونهٔ دو شاخهٔ عبارت گزینشی با یکدیگر سازگار نیست"))
            }
        }
        Expr::Binary { left, operator, right } => {
            let left_type = if operator == "=" {
                infer_assignment_target(left, context)?
            } else {
                infer(left, context)?
            };
            let right_type = infer(right, context)?;
            match operator.as_str() {
                "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>=" => {
                    if !is_assignable(left) {
                        return Err(type_error("سمت چپ انتساب باید یک متغیر، ویژگی یا خانهٔ آرایه باشد"));
                    }
                    if let Expr::Index { target, .. } = unlocated(left) {
                        if infer(target, context)? == Type::String {
                            return Err(type_error("رشته تغییرناپذیر است و نمی‌توان نویسهٔ آن را مستقیماً تغییر داد"));
                        }
                    }
                    if let Some((class_name, property_name)) = property_assignment_target(left, context)? {
                        if lookup_property_access(context.classes, &class_name, &property_name, &mut HashSet::new())
                            .is_some_and(|(_, has_set)| !has_set)
                        {
                            return Err(type_error(format!("ویژگی «{property_name}» فقط خواندنی است")));
                        }
                    }
                    let bitwise_assignment = matches!(operator.as_str(), "&=" | "|=" | "^=" | "<<=" | ">>=");
                    if bitwise_assignment && (left_type != Type::Int || right_type != Type::Int) {
                        return Err(type_error("عملگرهای بیتی و جابه‌جایی تنها به دو مقدار عدد صحیح نیاز دارند"));
                    }
                    if !expression_compatible(&left_type, right, &right_type, context)? {
                        return Err(type_error(format!("نمی‌توان مقدار {:?} را به {:?} نسبت داد", right_type, left_type)));
                    }
                    if operator != "=" && !bitwise_assignment && !numeric(&left_type) && !(operator == "+=" && left_type == Type::String) {
                        return Err(type_error("این عملگر انتساب برای این گونه‌ها معتبر نیست"));
                    }
                    Ok(left_type)
                }
                "+" if left_type == Type::String || right_type == Type::String => Ok(Type::String),
                "+" | "-" | "*" | "/" | "%" if numeric(&left_type) && numeric(&right_type) => Ok(promoted(&left_type, &right_type)),
                "<" | ">" | "<=" | ">=" if numeric(&left_type) && numeric(&right_type) => Ok(Type::Boolean),
                "==" | "!=" if compatible_with_classes(&left_type, &right_type, context.classes) || compatible_with_classes(&right_type, &left_type, context.classes) => Ok(Type::Boolean),
                "&&" | "||" if left_type == Type::Boolean && right_type == Type::Boolean => Ok(Type::Boolean),
                "&" | "|" | "^" | "<<" | ">>" if left_type == Type::Int && right_type == Type::Int => Ok(Type::Int),
                "&" | "|" | "^" | "<<" | ">>" if left_type == Type::Unknown || right_type == Type::Unknown => Ok(Type::Unknown),
                "&" | "|" | "^" | "<<" | ">>" => Err(type_error("عملگرهای بیتی و جابه‌جایی تنها به دو مقدار عدد صحیح نیاز دارند")),
                "+" | "-" | "*" | "/" | "%" => Err(type_error("عمل ریاضی به مقدارهای عددی سازگار نیاز دارد")),
                "&&" | "||" => Err(type_error("عملگر منطقی به دو مقدار درست‌نما نیاز دارد")),
                _ => Ok(Type::Unknown),
            }
        }
        Expr::Member { object, name } => {
            let object_type = infer_member_receiver(object, context)?;
            if let Type::Named(class_name) = object_type {
                if context.classes.contains_key(&class_name) {
                    if let Some((has_get, _)) = lookup_property_access(context.classes, &class_name, name, &mut HashSet::new()) {
                        if !has_get {
                            return Err(type_error(format!("ویژگی «{name}» فقط نوشتنی است و امکان خواندن ندارد")));
                        }
                    }
                    return lookup_field(context.classes, &class_name, name, &mut HashSet::new())
                        .ok_or_else(|| type_error(format!("ویژگی «{name}» در ردهٔ «{class_name}» تعریف نشده است")));
                }
            }
            Ok(Type::Unknown)
        }
        Expr::Call { callee, arguments } => {
            let class_qualified_call = match unlocated(callee) {
                Expr::Member { object, .. } => match unlocated(object) {
                    Expr::Name(class_name) => context.classes.contains_key(class_name) && !context.is_local(class_name),
                    _ => false,
                },
                _ => false,
            };
            let known_receiver = match unlocated(callee) {
                Expr::Member { object, .. } => match infer_member_receiver(object, context)? {
                    Type::Named(class_name) => context.classes.contains_key(&class_name),
                    _ => false,
                },
                _ => false,
            };
            let method = match unlocated(callee) {
                Expr::Name(name) => lookup_method(context.classes, context.class_name, name, &mut HashSet::new())
                    .or_else(|| context.functions.get(name).cloned()),
                Expr::Member { object, name } => {
                    match infer_member_receiver(object, context)? {
                        Type::Named(class_name) => {
                            lookup_method(context.classes, &class_name, name, &mut HashSet::new())
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(methods) = method {
                let has_static = methods.iter().any(|candidate| candidate.is_static);
                let has_instance = methods.iter().any(|candidate| !candidate.is_static);
                if class_qualified_call && (!has_static || has_instance) {
                    return Err(type_error("فراخوانی با نام رده تنها برای روش‌های ایستا و بدون سربار نمونه‌ای مجاز است"));
                }
                if !class_qualified_call && has_static && !has_instance {
                    if matches!(unlocated(callee), Expr::Member { .. }) {
                        return Err(type_error("روش ایستا باید با نام رده فراخوانی شود"));
                    }
                }
                if context.is_static && !class_qualified_call {
                    if let Expr::Name(name) = unlocated(callee) {
                        let class_methods = lookup_method(context.classes, context.class_name, name, &mut HashSet::new());
                        if class_methods.is_some_and(|candidates| candidates.iter().any(|candidate| !candidate.is_static)) {
                            return Err(type_error(format!("روش ایستای درون‌رده‌ای نمی‌تواند روش نمونه‌ای «{name}» را بدون گیرنده فراخوانی کند")));
                        }
                    }
                }
                let selected = resolve_overload(&methods, arguments, context)?;
                if class_qualified_call && !selected.is_static {
                    return Err(type_error("روش نمونه‌ای را نمی‌توان از راه نام رده فراخوانی کرد"));
                }
                if !class_qualified_call && selected.is_static
                    && matches!(unlocated(callee), Expr::Member { .. })
                {
                    return Err(type_error("روش ایستا باید با نام رده فراخوانی شود"));
                }
                Ok(selected.return_type)
            } else if matches!(unlocated(callee), Expr::Name(name) if matches!(name.as_str(), "Print" | "print" | "println" | "چاپ")) {
                for argument in arguments { let _ = infer(argument, context)?; }
                Ok(Type::Void)
            } else if known_receiver || !context.allow_unresolved_external {
                let name = match unlocated(callee) {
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
                } else if compatible_with_classes(&element_type, &current, context.classes) {
                    // Keep the existing element type when the new value widens into it.
                } else if compatible_with_classes(&current, &element_type, context.classes) {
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
            match target_type {
                Type::Array(element) => Ok(*element),
                Type::String => Ok(Type::Character),
                Type::Unknown => Ok(Type::Unknown),
                _ => Err(type_error("فقط آرایه یا رشته را می‌توان با نمایه خواند")),
            }
        }
    }
}

fn expression_compatible(
    expected: &Type,
    expression: &Expr,
    actual: &Type,
    context: &mut Context<'_>,
) -> Result<bool, TypeError> {
    if let (Type::Array(expected_element), Expr::Array(values), Type::Array(_)) =
        (expected, unlocated(expression), actual)
    {
        if values.is_empty() { return Ok(true); }
        for value in values {
            let actual_element = infer(value, context)?;
            if !expression_compatible(expected_element, value, &actual_element, context)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(compatible_with_classes(expected, actual, context.classes))
}

fn expression_conversion_cost(
    expected: &Type,
    actual: &Type,
    expression: &Expr,
    context: &mut Context<'_>,
) -> Result<Option<u32>, TypeError> {
    if let (Type::Array(expected_element), Expr::Array(values), Type::Array(_)) =
        (expected, unlocated(expression), actual)
    {
        if values.is_empty() { return Ok(Some(1)); }
        let mut total = 0;
        for value in values {
            let actual_element = infer(value, context)?;
            let Some(cost) = expression_conversion_cost(expected_element, &actual_element, value, context)? else {
                return Ok(None);
            };
            total += cost;
        }
        return Ok(Some(total));
    }
    Ok(conversion_cost(expected, actual, context.classes))
}

fn conversion_cost(expected: &Type, actual: &Type, classes: &HashMap<String, ClassInfo>) -> Option<u32> {
    if expected == actual { return Some(0); }
    if *expected == Type::Unknown || *actual == Type::Unknown { return Some(4); }
    match (expected, actual) {
        (Type::Float, Type::Int) | (Type::Double, Type::Float) => Some(1),
        (Type::Double, Type::Int) => Some(2),
        (Type::Named(base), Type::Named(derived)) if is_subtype(derived, base, classes) => {
            let mut pending = VecDeque::from([(derived.as_str(), 0u32)]);
            let mut visited = HashSet::new();
            while let Some((current, distance)) = pending.pop_front() {
                if current == base { return Some(2 + distance.max(1)); }
                if !visited.insert(current.to_string()) { continue; }
                if let Some(info) = classes.get(current) {
                    if let Some(parent) = info.base.as_deref() { pending.push_back((parent, distance + 1)); }
                    for interface in &info.interfaces { pending.push_back((interface.as_str(), distance + 1)); }
                }
            }
            None
        }
        (Type::Named(_) | Type::Array(_) | Type::String, Type::Null) => Some(3),
        (Type::Array(target), Type::Array(value)) if target == value => Some(0),
        _ => None,
    }
}

fn resolve_overload(candidates: &[MethodInfo], arguments: &[Expr], context: &mut Context<'_>) -> Result<MethodInfo, TypeError> {
    let mut actual_types = Vec::with_capacity(arguments.len());
    for argument in arguments { actual_types.push(infer(argument, context)?); }
    let mut matches: Vec<(u32, MethodInfo)> = Vec::new();
    for candidate in candidates {
        if candidate.parameters.len() != actual_types.len() { continue; }
        let mut score = 0u32;
        let mut valid = true;
        for ((expected, actual), argument) in candidate.parameters.iter().zip(&actual_types).zip(arguments) {
            if let Some(cost) = expression_conversion_cost(expected, actual, argument, context)? {
                score += cost;
            } else {
                valid = false;
                break;
            }
        }
        if valid { matches.push((score, candidate.clone())); }
    }
    if matches.is_empty() {
        if !candidates.iter().any(|candidate| candidate.parameters.len() == arguments.len()) {
            return Err(type_error(format!("هیچ سرباری با {} ورودی پیدا نشد", arguments.len())));
        }
        return Err(type_error("گونهٔ ورودی‌ها با هیچ سربار تابع یا روش سازگار نیست"));
    }
    matches.sort_by_key(|(score, _)| *score);
    if matches.len() > 1 && matches[0].0 == matches[1].0 {
        return Err(type_error("فراخوانی مبهم است؛ بیش از یک سربار با امتیاز یکسان سازگار است"));
    }
    Ok(matches.remove(0).1)
}

fn literal_boolean(expression: &Expr) -> Option<bool> {
    match unlocated(expression) {
        Expr::Boolean(value) => Some(*value),
        Expr::Group(inner) => literal_boolean(inner),
        _ => None,
    }
}

fn is_literal_true(expression: &Expr) -> bool {
    literal_boolean(expression) == Some(true)
}

fn contains_break_for_current_loop(statement: &Statement) -> bool {
    match statement {
        Statement::Located { statement, .. } => contains_break_for_current_loop(statement),
        Statement::Break => true,
        Statement::Block(statements) => statements.iter().any(contains_break_for_current_loop),
        Statement::If { condition, then_branch, else_branch } => {
            match literal_boolean(condition) {
                Some(true) => contains_break_for_current_loop(then_branch),
                Some(false) => else_branch.as_deref().is_some_and(contains_break_for_current_loop),
                None => contains_break_for_current_loop(then_branch)
                    || else_branch.as_deref().is_some_and(contains_break_for_current_loop),
            }
        }
        // A break inside a nested loop belongs to that loop, not this one.
        Statement::While { .. } | Statement::DoWhile { .. } | Statement::For { .. } => false,
        _ => false,
    }
}

fn contains_continue_for_current_loop(statement: &Statement) -> bool {
    match statement {
        Statement::Located { statement, .. } => contains_continue_for_current_loop(statement),
        Statement::Continue => true,
        Statement::Block(statements) => statements.iter().any(contains_continue_for_current_loop),
        Statement::If { condition, then_branch, else_branch } => {
            match literal_boolean(condition) {
                Some(true) => contains_continue_for_current_loop(then_branch),
                Some(false) => else_branch.as_deref().is_some_and(contains_continue_for_current_loop),
                None => contains_continue_for_current_loop(then_branch)
                    || else_branch.as_deref().is_some_and(contains_continue_for_current_loop),
            }
        }
        Statement::While { .. } | Statement::DoWhile { .. } | Statement::For { .. } => false,
        _ => false,
    }
}

fn statements_can_fall_through(statements: &[Statement]) -> bool {
    for statement in statements {
        if !statement_can_fall_through(statement) {
            return false;
        }
    }
    true
}

fn statement_can_fall_through(statement: &Statement) -> bool {
    match statement {
        Statement::Located { statement, .. } => statement_can_fall_through(statement),
        Statement::Return(_) | Statement::Break | Statement::Continue => false,
        Statement::Block(statements) => statements_can_fall_through(statements),
        Statement::If { condition, then_branch, else_branch } => {
            match literal_boolean(condition) {
                Some(true) => statement_can_fall_through(then_branch),
                Some(false) => else_branch.as_deref().is_none_or(statement_can_fall_through),
                None => match else_branch {
                    Some(else_branch) => statement_can_fall_through(then_branch)
                        || statement_can_fall_through(else_branch),
                    None => true,
                },
            }
        }
        Statement::While { condition, body } => {
            !(is_literal_true(condition) && !contains_break_for_current_loop(body))
        }
        Statement::DoWhile { condition, body } => {
            let exits_through_condition = !is_literal_true(condition);
            let body_always_returns = !statement_can_fall_through(body)
                && !contains_break_for_current_loop(body)
                && !contains_continue_for_current_loop(body);
            !(body_always_returns || (!exits_through_condition && !contains_break_for_current_loop(body)))
        }
        Statement::For { condition, body, .. } => {
            let condition_is_infinite = condition.as_ref().is_none_or(is_literal_true);
            !(condition_is_infinite && !contains_break_for_current_loop(body))
        }
        _ => true,
    }
}

fn check_return_coverage(
    name: &str,
    return_type: &Type,
    statements: &[Statement],
) -> Result<(), TypeError> {
    if *return_type != Type::Void && statements_can_fall_through(statements) {
        return Err(type_error(format!(
            "تابع «{name}» از گونهٔ {:?} ممکن است بدون بازگرداندن مقدار به پایان برسد",
            return_type
        )));
    }
    Ok(())
}

fn check_statements(statements: &[Statement], context: &mut Context<'_>) -> Result<(), TypeError> {
    for statement in statements {
        match statement {
            Statement::Located { statement, line, column } => {
                check_statement(statement, context).map_err(|error| error.at(*line, *column))?;
            }
            Statement::Block(inner) => {
                context.push_scope();
                check_statements(inner, context)?;
                context.pop_scope();
            }
            Statement::Return(value) => {
                let expected_return = context.expected_return.clone();
                let actual = if let Some(value) = value { infer(value, context)? } else { Type::Void };
                if let Some(value) = value {
                    if !expression_compatible(&expected_return, value, &actual, context)? {
                        return Err(type_error(format!("تابع باید {:?} بازگرداند، اما {:?} بازگردانده شد", expected_return, actual)));
                    }
                } else if !compatible_with_classes(&expected_return, &actual, context.classes) {
                    return Err(type_error(format!("تابع باید {:?} بازگرداند، اما {:?} بازگردانده شد", expected_return, actual)));
                }
            }
            Statement::Variable { name, ty, initializer } => {
                let declared = if ty == "var" || ty == "خودکار" {
                    if let Some(value) = initializer {
                        if contains_empty_array_literal(value) {
                            return Err(type_error(format!("گونهٔ آرایهٔ متغیر خودکار «{name}» از آرایهٔ خالی قابل برداشت نیست؛ گونه را صریح بنویسید")));
                        }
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
                    if !expression_compatible(&declared, value, &actual, context)? {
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
                check_scoped_statement(then_branch, context)?;
                if let Some(branch) = else_branch { check_scoped_statement(branch, context)?; }
            }
            Statement::DoWhile { body, condition } => {
                context.loop_depth += 1;
                let body_result = check_scoped_statement(body, context);
                context.loop_depth -= 1;
                body_result?;
                let condition_type = infer(condition, context)?;
                if condition_type != Type::Boolean && condition_type != Type::Unknown {
                    return Err(type_error("شرط حلقه باید از گونهٔ درست‌نما باشد"));
                }
            }
            Statement::While { condition, body } => {
                let condition_type = infer(condition, context)?;
                if condition_type != Type::Boolean && condition_type != Type::Unknown {
                    return Err(type_error("شرط حلقه باید از گونهٔ درست‌نما باشد"));
                }
                context.loop_depth += 1;
                let result = check_scoped_statement(body, context);
                context.loop_depth -= 1;
                result?;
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
                context.loop_depth += 1;
                let result = check_scoped_statement(body, context);
                context.loop_depth -= 1;
                result?;
                context.pop_scope();
            }
            Statement::Break | Statement::Continue => {
                if context.loop_depth == 0 {
                    return Err(type_error("دستورهای شکستن و ادامه فقط درون حلقه مجاز هستند"));
                }
            }
            Statement::Expression(expression) => { let _ = infer(expression, context)?; }
        }
    }
    Ok(())
}

fn check_statement(statement: &Statement, context: &mut Context<'_>) -> Result<(), TypeError> {
    check_statements(std::slice::from_ref(statement), context)
}

fn is_block_statement(statement: &Statement) -> bool {
    match statement {
        Statement::Located { statement, .. } => is_block_statement(statement),
        Statement::Block(_) => true,
        _ => false,
    }
}

fn check_scoped_statement(statement: &Statement, context: &mut Context<'_>) -> Result<(), TypeError> {
    if is_block_statement(statement) {
        check_statement(statement, context)
    } else {
        context.push_scope();
        let result = check_statement(statement, context);
        context.pop_scope();
        result
    }
}


#[derive(Clone, Default)]
struct AssignmentState {
    scopes: Vec<HashMap<String, bool>>,
}

impl AssignmentState {
    fn new() -> Self { Self { scopes: vec![HashMap::new()] } }
    fn push(&mut self) { self.scopes.push(HashMap::new()); }
    fn pop(&mut self) { if self.scopes.len() > 1 { self.scopes.pop(); } }
    fn declare(&mut self, name: &str, initialized: bool) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), initialized);
        }
    }
    fn initialized(&self, name: &str) -> Option<bool> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name).copied())
    }
    fn assign(&mut self, name: &str) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(value) = scope.get_mut(name) { *value = true; return; }
        }
    }
    fn merge_branches(&mut self, left: &Self, right: &Self) {
        for (index, scope) in self.scopes.iter_mut().enumerate() {
            for (name, value) in scope.iter_mut() {
                let a = left.scopes.get(index).and_then(|s| s.get(name)).copied().unwrap_or(*value);
                let b = right.scopes.get(index).and_then(|s| s.get(name)).copied().unwrap_or(*value);
                *value = a && b;
            }
        }
    }
}

fn check_expression_assignment(expression: &Expr, state: &mut AssignmentState) -> Result<(), TypeError> {
    if let Expr::Located { expression, line, column } = expression {
        return check_expression_assignment(expression, state).map_err(|error| error.at(*line, *column));
    }
    match expression {
        Expr::Located { .. } => unreachable!("located expressions are handled before traversal"),
        Expr::Name(name) => {
            if state.initialized(name) == Some(false) {
                return Err(type_error(format!("متغیر «{name}» پیش از مقداردهی خوانده شده است")));
            }
        }
        Expr::Binary { left, operator, right } if matches!(operator.as_str(), "=" | "+=" | "-=" | "*=" | "/=") => {
            if operator != "=" {
                check_expression_assignment(left, state)?;
            } else {
                match unlocated(left) {
                    Expr::Name(_) => {}
                    Expr::Member { object, .. } => check_expression_assignment(object, state)?,
                    Expr::Index { target, index } => {
                        check_expression_assignment(target, state)?;
                        check_expression_assignment(index, state)?;
                    }
                    Expr::Group(inner) => check_expression_assignment(inner, state)?,
                    _ => {}
                }
            }
            check_expression_assignment(right, state)?;
            if operator == "=" {
                if let Expr::Name(name) = unlocated(left) { state.assign(name); }
                if let Expr::Group(inner) = unlocated(left) {
                    if let Expr::Name(name) = unlocated(inner) { state.assign(name); }
                }
            }
        }
        Expr::Binary { left, operator, right } if operator == "&&" || operator == "||" => {
            // Short-circuit operators may skip the RHS. Check its reads and
            // nested expressions on a forked state, but do not let assignments
            // made there become definitely initialized after the expression.
            check_expression_assignment(left, state)?;
            let mut conditional_state = state.clone();
            check_expression_assignment(right, &mut conditional_state)?;
        }
        Expr::Conditional { condition, when_true, when_false } => {
            check_expression_assignment(condition, state)?;
            let mut true_state = state.clone();
            let mut false_state = state.clone();
            check_expression_assignment(when_true, &mut true_state)?;
            check_expression_assignment(when_false, &mut false_state)?;
        }
        Expr::Binary { left, right, .. } => {
            check_expression_assignment(left, state)?;
            check_expression_assignment(right, state)?;
        }
        Expr::Unary { operand, .. } | Expr::Group(operand) => check_expression_assignment(operand, state)?,
        Expr::New { arguments, .. } | Expr::Array(arguments) => {
            for argument in arguments { check_expression_assignment(argument, state)?; }
        }
        Expr::Member { object, .. } => check_expression_assignment(object, state)?,
        Expr::Call { callee, arguments } => {
            check_expression_assignment(callee, state)?;
            for argument in arguments { check_expression_assignment(argument, state)?; }
        }
        Expr::Index { target, index } => {
            check_expression_assignment(target, state)?;
            check_expression_assignment(index, state)?;
        }
        Expr::Number(_) | Expr::String(_) | Expr::Character(_) | Expr::Boolean(_) | Expr::Null | Expr::This => {}
    }
    Ok(())
}

fn check_assignment_statements(statements: &[Statement], state: &mut AssignmentState) -> Result<(), TypeError> {
    for statement in statements {
        match statement {
            Statement::Located { statement, line, column } => {
                check_assignment_statement(statement, state).map_err(|error| error.at(*line, *column))?;
            }
            Statement::Block(inner) => {
                state.push();
                check_assignment_statements(inner, state)?;
                state.pop();
            }
            Statement::Return(value) => {
                if let Some(value) = value { check_expression_assignment(value, state)?; }
            }
            Statement::Variable { name, initializer, .. } => {
                if let Some(value) = initializer { check_expression_assignment(value, state)?; }
                state.declare(name, initializer.is_some());
            }
            Statement::If { condition, then_branch, else_branch } => {
                check_expression_assignment(condition, state)?;
                let before = state.clone();
                let mut then_state = before.clone();
                check_assignment_scoped_statement(then_branch, &mut then_state)?;
                let mut else_state = before.clone();
                if let Some(branch) = else_branch {
                    check_assignment_scoped_statement(branch, &mut else_state)?;
                }
                match (literal_boolean(condition), else_branch) {
                    (Some(true), _) => *state = then_state,
                    (Some(false), Some(_)) => *state = else_state,
                    (Some(false), None) => {}
                    (None, Some(branch)) if !statement_can_fall_through(then_branch) && statement_can_fall_through(branch) => {
                        // The then path cannot reach the following statement. Only
                        // the else path contributes to definite assignment.
                        *state = else_state;
                    }
                    (None, Some(branch)) if statement_can_fall_through(then_branch) && !statement_can_fall_through(branch) => {
                        // The else path cannot reach the following statement, so only the then path continues.
                        *state = then_state;
                    }
                    _ => state.merge_branches(&then_state, &else_state),
                }
            }
            Statement::DoWhile { body, condition } => {
                let mut loop_state = state.clone();
                check_assignment_scoped_statement(body, &mut loop_state)?;
                check_expression_assignment(condition, &mut loop_state)?;
            }
            Statement::While { condition, body } => {
                check_expression_assignment(condition, state)?;
                let mut loop_state = state.clone();
                check_assignment_scoped_statement(body, &mut loop_state)?;
            }
            Statement::For { initializer, condition, increment, body } => {
                state.push();
                if let Some(initializer) = initializer { check_assignment_statement(initializer, state)?; }
                if let Some(condition) = condition { check_expression_assignment(condition, state)?; }
                let mut loop_state = state.clone();
                check_assignment_scoped_statement(body, &mut loop_state)?;
                if let Some(increment) = increment { check_expression_assignment(increment, &mut loop_state)?; }
                state.pop();
            }
            Statement::Expression(expression) => check_expression_assignment(expression, state)?,
            Statement::Break | Statement::Continue => {}
        }
    }
    Ok(())
}

fn check_assignment_statement(statement: &Statement, state: &mut AssignmentState) -> Result<(), TypeError> {
    check_assignment_statements(std::slice::from_ref(statement), state)
}

fn check_assignment_scoped_statement(
    statement: &Statement,
    state: &mut AssignmentState,
) -> Result<(), TypeError> {
    if matches!(unlocated_statement(statement), Statement::Block(_)) {
        check_assignment_statement(statement, state)
    } else {
        state.push();
        let result = check_assignment_statement(statement, state);
        state.pop();
        result
    }
}

fn unlocated_statement(mut statement: &Statement) -> &Statement {
    while let Statement::Located { statement: inner, .. } = statement {
        statement = inner;
    }
    statement
}

fn check_definite_assignment(parameters: &[crate::parser::Parameter], body: &[Statement]) -> Result<(), TypeError> {
    let mut state = AssignmentState::new();
    for parameter in parameters { state.declare(&parameter.name, true); }
    check_assignment_statements(body, &mut state)
}

fn signature(function: &Function) -> MethodInfo {
    MethodInfo {
        return_type: type_from_name(&function.return_type),
        parameters: function.parameters.iter().map(|p| type_from_name(&p.ty)).collect(),
        is_static: function.is_static,
    }
}

fn canonical_type_name(name: &str) -> String {
    if let Some(element) = name.strip_suffix("[]") {
        return format!("{}[]", canonical_type_name(element));
    }
    match name {
        "int" | "عدد" => "int".into(),
        "float" | "اعشاری" => "float".into(),
        "double" | "دوریز" => "double".into(),
        "string" | "رشته" => "string".into(),
        "char" | "نویسه" => "char".into(),
        "bool" | "درست‌نما" => "bool".into(),
        "void" | "تهی" => "void".into(),
        "var" | "خودکار" => "var".into(),
        other => other.to_string(),
    }
}

fn validate_unique_parameters(
    parameters: &[crate::parser::Parameter],
    owner: &str,
) -> Result<(), TypeError> {
    let mut names = HashSet::new();
    for parameter in parameters {
        if !names.insert(parameter.name.as_str()) {
            return Err(type_error(format!(
                "نام ورودی «{}» در «{}» تکراری است",
                parameter.name, owner
            )));
        }
    }
    Ok(())
}

fn validate_unique_declarations(program: &Program) -> Result<(), TypeError> {
    let mut type_names = HashSet::new();
    let mut function_signatures: HashMap<&str, HashSet<Vec<String>>> = HashMap::new();

    for item in &program.items {
        match item {
            Item::Class { name, .. } | Item::Struct { name, .. } | Item::Interface { name, .. } => {
                if !type_names.insert(name.as_str()) {
                    return Err(type_error(format!("گونهٔ «{name}» بیش از یک بار تعریف شده است")));
                }
            }
            Item::Function(function) => {
                validate_unique_parameters(&function.parameters, &function.name)?;
                let signature: Vec<String> = function.parameters.iter().map(|parameter| canonical_type_name(&parameter.ty)).collect();
                if !function_signatures.entry(&function.name).or_default().insert(signature) {
                    return Err(type_error(format!("تابع «{}» با همین گونه‌های ورودی دوباره تعریف شده است", function.name))
                        .at(function.line, function.column));
                }
            }
            Item::Import(_) => {}
        }
    }

    for item in &program.items {
        let (class_name, members) = match item {
            Item::Class { name, members, .. }
            | Item::Struct { name, members, .. }
            | Item::Interface { name, members, .. } => (name, members),
            _ => continue,
        };
        let mut member_kinds: HashMap<&str, &'static str> = HashMap::new();
        let mut method_signatures: HashMap<&str, HashSet<Vec<String>>> = HashMap::new();
        let mut method_staticness: HashMap<&str, bool> = HashMap::new();
        let mut constructor_signatures: HashSet<Vec<String>> = HashSet::new();

        for member in members {
            match member {
                Member::Field { name, .. } | Member::Property { name, .. } => {
                    let kind = if matches!(member, Member::Field { .. }) { "field" } else { "property" };
                    if member_kinds.insert(name, kind).is_some() {
                        return Err(type_error(format!("عضو «{name}» در ردهٔ «{class_name}» تکراری یا هم‌نام با عضو دیگری است")));
                    }
                }
                Member::Method(function) => {
                    validate_unique_parameters(&function.parameters, &format!("{class_name}::{}", function.name))?;
                    if member_kinds.get(function.name.as_str()).is_some_and(|kind| *kind != "method") {
                        return Err(type_error(format!("نام روش «{}» با یک ویژگی یا ویژگی‌داده در ردهٔ «{class_name}» تداخل دارد", function.name))
                            .at(function.line, function.column));
                    }
                    member_kinds.insert(&function.name, "method");
                    if method_staticness.get(function.name.as_str()).is_some_and(|is_static| *is_static != function.is_static) {
                        return Err(type_error(format!(
                            "همهٔ سربارهای روش «{}» در ردهٔ «{class_name}» باید از نظر ایستا یا نمونه‌ای بودن یکسان باشند",
                            function.name
                        )).at(function.line, function.column));
                    }
                    method_staticness.insert(&function.name, function.is_static);
                    let signature: Vec<String> = function.parameters.iter().map(|parameter| canonical_type_name(&parameter.ty)).collect();
                    if !method_signatures.entry(&function.name).or_default().insert(signature) {
                        return Err(type_error(format!("روش «{}» در ردهٔ «{class_name}» با همین گونه‌های ورودی دوباره تعریف شده است", function.name))
                            .at(function.line, function.column));
                    }
                }
                Member::Constructor { parameters, .. } => {
                    validate_unique_parameters(parameters, &format!("{class_name} constructor"))?;
                    let signature: Vec<String> = parameters.iter().map(|parameter| canonical_type_name(&parameter.ty)).collect();
                    if !constructor_signatures.insert(signature) {
                        return Err(type_error(format!("سازندهٔ ردهٔ «{class_name}» با همین گونه‌های ورودی دوباره تعریف شده است")));
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn check(program: &Program) -> Result<(), TypeError> {
    validate_unique_declarations(program)?;
    let mut functions: HashMap<String, Vec<MethodInfo>> = HashMap::new();
    for item in &program.items {
        if let Item::Function(function) = item {
            functions.entry(function.name.clone()).or_default().push(signature(function));
        }
    }
    let allow_unresolved_external = program.items.iter().any(|item| matches!(item, Item::Import(_)));
    let mut classes = HashMap::new();
    for item in &program.items {
        let (base, interfaces) = match item {
            Item::Class { base, interfaces, .. } => (base.clone(), interfaces.clone()),
            Item::Struct { interfaces, .. } => (None, interfaces.clone()),
            Item::Interface { base, .. } => (base.clone(), Vec::new()),
            _ => (None, Vec::new()),
        };
        match item {
            Item::Class { name, members, .. } | Item::Struct { name, members, .. } | Item::Interface { name, members, .. } => {
                let mut info = ClassInfo::default();
                info.base = base;
                info.interfaces = interfaces;
                info.is_interface = matches!(item, Item::Interface { .. });
                info.is_struct = matches!(item, Item::Struct { .. });
                for member in members {
                    match member {
                        Member::Field { name, ty, .. } => {
                            info.fields.insert(name.clone(), type_from_name(ty));
                        }
                        Member::Property { name, ty, has_get, has_set } => {
                            info.fields.insert(name.clone(), type_from_name(ty));
                            info.properties.insert(name.clone(), (*has_get, *has_set));
                        }
                        Member::Method(function) => { info.methods.entry(function.name.clone()).or_default().push(signature(function)); }
                        Member::Constructor { parameters, .. } => {
                            info.methods.entry(name.clone()).or_default().push(MethodInfo {
                                return_type: Type::Void,
                                parameters: parameters.iter().map(|p| type_from_name(&p.ty)).collect(),
                                is_static: false,
                            });
                        }
                    }
                }
                classes.insert(name.clone(), info);
            }
            _ => {}
        }
    }

    validate_struct_layouts(&classes)?;
    validate_inheritance(&classes, allow_unresolved_external)?;
    validate_method_overrides(&classes)?;
    validate_interface_implementations(&classes)?;

    for item in &program.items {
        match item {
            Item::Class { name, members, .. } | Item::Struct { name, members, .. } | Item::Interface { name, members, .. } => {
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
                            let mut context = Context::new(name, &classes, &functions, Type::Void);
                            context.allow_unresolved_external = allow_unresolved_external;
                            let expected = type_from_name(ty);
                            let actual = infer(value, &mut context)?;
                            if !expression_compatible(&expected, value, &actual, &mut context)? {
                                return Err(type_error(format!("مقدار آغازین ویژگی «{field_name}» با گونهٔ آن سازگار نیست")));
                            }
                        }
                        Member::Method(function) => {
                            if classes.get(name).is_some_and(|info| info.is_interface) {
                                // Interface methods are signatures, not executable bodies.
                                continue;
                            }
                            validate_declared_type(&function.return_type, &classes, true)?;
                            for parameter in &function.parameters {
                                validate_declared_type(&parameter.ty, &classes, false)?;
                            }
                            let return_type = type_from_name(&function.return_type);
                            if !function.body.is_empty() {
                                check_return_coverage(&function.name, &return_type, &function.body).map_err(|error| error.at(function.line, function.column))?;
                            }
                            let mut context = Context::new(name, &classes, &functions, return_type);
                            context.is_static = function.is_static;
                            context.allow_unresolved_external = allow_unresolved_external;
                            for parameter in &function.parameters { context.declare(&parameter.name, type_from_name(&parameter.ty)); }
                            check_statements(&function.body, &mut context).map_err(|error| error.at(function.line, function.column))?;
                            check_definite_assignment(&function.parameters, &function.body).map_err(|error| error.at(function.line, function.column))?;
                        }
                        Member::Constructor { parameters, body } => {
                            let mut context = Context::new(name, &classes, &functions, Type::Void);
                            context.allow_unresolved_external = allow_unresolved_external;
                            for parameter in parameters {
                                validate_declared_type(&parameter.ty, &classes, false)?;
                                context.declare(&parameter.name, type_from_name(&parameter.ty));
                            }
                            check_statements(body, &mut context)?;
                            check_definite_assignment(parameters, body)?;
                        }
                        _ => {}
                    }
                }
            }
            Item::Function(function) => {
                validate_declared_type(&function.return_type, &classes, true)?;
                for parameter in &function.parameters {
                    validate_declared_type(&parameter.ty, &classes, false)?;
                }
                let return_type = type_from_name(&function.return_type);
                check_return_coverage(&function.name, &return_type, &function.body)?;
                let mut context = Context::new("", &classes, &functions, return_type);
                context.allow_unresolved_external = allow_unresolved_external;
                for parameter in &function.parameters { context.declare(&parameter.name, type_from_name(&parameter.ty)); }
                check_statements(&function.body, &mut context)?;
                check_definite_assignment(&function.parameters, &function.body)?;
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
    fn rejects_duplicate_type_declarations() {
        let source = "رده بازیکن {} ساختار بازیکن {}";
        assert!(compile_check(source).unwrap_err().message.contains("بیش از یک بار"));
    }

    #[test]
    fn rejects_duplicate_top_level_function_signatures() {
        let source = "عدد جمع(عدد الف) { بازگردان الف؛ } عدد جمع(عدد ب) { بازگردان ب؛ }";
        assert!(compile_check(source).unwrap_err().message.contains("دوباره تعریف"));
    }

    #[test]
    fn permits_distinct_overloads_but_rejects_duplicate_method_signatures() {
        let valid = "رده مبدل { عدد تبدیل(عدد مقدار) { بازگردان مقدار؛ } رشته تبدیل(رشته مقدار) { بازگردان مقدار؛ } }";
        let invalid = "رده مبدل { عدد تبدیل(عدد مقدار) { بازگردان مقدار؛ } عدد تبدیل(عدد ورودی) { بازگردان ورودی؛ } }";
        assert!(compile_check(valid).is_ok());
        assert!(compile_check(invalid).unwrap_err().message.contains("دوباره تعریف"));
    }

    #[test]
    fn rejects_duplicate_fields_and_field_method_name_collisions() {
        let duplicate = "رده بازیکن { عدد جان؛ رشته جان؛ }";
        let collision = "رده بازیکن { عدد جان؛ عدد جان() { بازگردان ۱؛ } }";
        assert!(compile_check(duplicate).unwrap_err().message.contains("تکراری"));
        assert!(compile_check(collision).unwrap_err().message.contains("تداخل"));
    }

    #[test]
    fn rejects_duplicate_signatures_across_english_and_persian_type_aliases() {
        let source = "عدد جمع(عدد مقدار) { بازگردان مقدار؛ } عدد جمع(int value) { بازگردان value؛ }";
        assert!(compile_check(source).unwrap_err().message.contains("دوباره تعریف"));
    }

    #[test]
    fn rejects_duplicate_parameter_names() {
        let source = "عدد جمع(عدد مقدار، عدد مقدار) { بازگردان مقدار؛ }";
        assert!(compile_check(source).unwrap_err().message.contains("ورودی"));
    }

    #[test]
    fn reports_type_errors_at_the_failing_expression() {
        let source = "رده برنامه {\n  تهی آغاز() {\n    چاپ(شناسه_گمشده)؛\n  }\n}";
        let error = compile_check(source).unwrap_err();
        assert_eq!((error.line, error.column), (3, 9));
        assert!(error.message.contains("شناسهٔ"));
    }

    #[test]
    fn reports_binary_type_errors_at_the_operator() {
        let source = "رده برنامه {\n  تهی آغاز() {\n    چاپ(۱ + درست)؛\n  }\n}";
        let error = compile_check(source).unwrap_err();
        assert_eq!((error.line, error.column), (3, 11));
        assert!(error.message.contains("عمل ریاضی"));
    }

    #[test]
    fn checks_top_level_function_parameter_and_return_types() {
        let valid = "همگانی عدد جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ }";
        let invalid = "همگانی رشته جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ }";
        assert!(compile_check(valid).is_ok());
        assert!(compile_check(invalid).is_err());
    }


    #[test]
    fn resolves_overloaded_top_level_functions_by_exact_type() {
        let source = "همگانی عدد گزینش(عدد مقدار) { بازگردان مقدار؛ } همگانی رشته گزینش(رشته مقدار) { بازگردان مقدار؛ } رده برنامه { تهی آغاز() { عدد عددی = گزینش(۱)؛ رشته متنی = گزینش(\"رافوک\")؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn prefers_the_least_costly_numeric_overload() {
        let source = "همگانی اعشاری گزینش(اعشاری مقدار) { بازگردان مقدار؛ } همگانی دوریز گزینش(دوریز مقدار) { بازگردان مقدار؛ } رده برنامه { تهی آغاز() { اعشاری پاسخ = گزینش(۱)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_ambiguous_overload_calls() {
        let source = "رده شیء {} همگانی رشته گزینش(رشته مقدار) { بازگردان \"الف\"؛ } همگانی رشته گزینش(شیء مقدار) { بازگردان \"ب\"؛ } رده برنامه { تهی آغاز() { خودکار پاسخ = گزینش(تهی‌ارجاع)؛ } }";
        assert!(compile_check(source).is_err());
    }


    #[test]
    fn derived_method_overrides_matching_inherited_signature() {
        let source = "رده پایه { عدد تبدیل(عدد مقدار) { بازگردان مقدار؛ } } رده فرزند: پایه { عدد تبدیل(عدد مقدار) { بازگردان مقدار؛ } تهی آغاز() { عدد پاسخ = تبدیل(۱)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn resolves_overloaded_methods_and_constructors() {
        let source = "رده بازیکن { بازیکن(عدد مقدار) {} بازیکن(رشته مقدار) {} عدد تبدیل(عدد مقدار) { بازگردان مقدار؛ } رشته تبدیل(رشته مقدار) { بازگردان مقدار؛ } تهی آغاز() { خودکار الف = نو بازیکن(۱)؛ خودکار ب = نو بازیکن(\"نام\")؛ عدد عددی = تبدیل(۲)؛ رشته متنی = تبدیل(\"نام\")؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn resolves_calls_to_top_level_functions() {
        let source = "همگانی عدد جمع(عدد راست، عدد چپ) { بازگردان راست + چپ؛ } رده برنامه { تهی آغاز() { خودکار پاسخ = جمع(۱، ۲)؛ چاپ(پاسخ)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn supports_unicode_string_indexing_as_character() {
        let source = "رده برنامه { تهی آغاز() { رشته پیام = \"سلام\"؛ نویسه نخست = پیام[۰]؛ چاپ(نخست)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_assignment_to_string_index() {
        let source = "رده برنامه { تهی آغاز() { رشته پیام = \"سلام\"؛ پیام[۰] = 'ب'؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_reading_setter_only_property_without_qualification() {
        let source = "رده نمونه { عدد داده { set؛ } عدد دریافت() { بازگردان داده؛ } }";
        assert!(compile_check(source).unwrap_err().message.contains("فقط نوشتنی"));
    }

    #[test]
    fn rejects_reading_setter_only_properties() {
        let source = "رده نمونه { عدد داده { set؛ } } تهی آغاز() { نمونه مورد = نو نمونه()؛ چاپ(مورد.داده)؛ }";
        assert!(compile_check(source).unwrap_err().message.contains("فقط نوشتنی"));
    }

    #[test]
    fn accepts_assignment_to_setter_only_properties() {
        let source = "رده نمونه { عدد داده { set؛ } } تهی آغاز() { نمونه مورد = نو نمونه()؛ مورد.داده = ۱؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_reading_getter_only_properties() {
        let source = "رده نمونه { عدد داده { دریافت؛ } } تهی آغاز() { نمونه مورد = نو نمونه()؛ چاپ(مورد.داده)؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_assignment_to_getter_only_property() {
        let source = "رده بازیکن { عدد جان { دریافت؛ } } تهی آغاز() { بازیکن مورد = نو بازیکن()؛ مورد.جان = ۵؛ }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn checks_array_inference_and_indexing() {
        let source = "رده برنامه { تهی آغاز() { خودکار داده‌ها = [۱، ۲، ۳]؛ خودکار نخست = داده‌ها[۰]؛ چاپ(نخست)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_indexing_a_known_non_array_value() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار = ۱؛ خودکار مقدار = شمار[۰]؛ } }";
        assert!(compile_check(source).is_err());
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
        let source = "رده برنامه { تهی آغاز() { نویسه حرف = 'ا'؛ } }";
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
    fn imports_do_not_hide_unresolved_local_identifiers() {
        let source = "استفاده از engine؛ رده برنامه { تهی آغاز() { چاپ(مقدار_گمشده)؛ } }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("شناسهٔ"));
    }

    #[test]
    fn imports_allow_unresolved_external_static_receivers() {
        let source = "استفاده از engine؛ رده برنامه { تهی آغاز() { Log.Info(\"ready\"); } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn imports_do_not_hide_unknown_methods_on_known_types() {
        let source = "استفاده از engine؛ رده Widget {} رده برنامه { تهی آغاز() { Widget item = new Widget(); item.Missing(); } }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("Missing"));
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
    fn typechecks_interpolated_strings_with_non_string_expressions() {
        let source = "رشته قالب(عدد امتیاز) { بازگردان $\"Score: {امتیاز + ۱}\"؛ }";
        assert!(compile_check(source).is_ok());
    }



    #[test]
    fn checks_definite_assignment_inside_constructors() {
        let source = "رده برنامه { برنامه() { عدد شمار؛ چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_err());
    }



    #[test]
    fn rejects_covariant_assignments_between_mutable_arrays() {
        let source = "رده موجود {} رده بازیکن: موجود {} رده برنامه { تهی آغاز() { بازیکن[] بازیکنان = [نو بازیکن()]؛ موجود[] موجودات = بازیکنان؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_mutable_array_assignments_with_identical_element_types() {
        let source = "رده بازیکن {} رده برنامه { تهی آغاز() { بازیکن[] نخست = [نو بازیکن()]؛ بازیکن[] دوم = نخست؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_numeric_widening_between_mutable_array_types() {
        let source = "رده برنامه { تهی آغاز() { عدد[] صحیح‌ها = [۱، ۲]؛ دوریز[] اعشاری‌ها = صحیح‌ها؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_covariant_array_arguments_during_overload_resolution() {
        let source = "رده موجود {} رده بازیکن: موجود {} همگانی تهی پذیرش(موجود[] مقدار) {} رده برنامه { تهی آغاز() { بازیکن[] بازیکنان = [نو بازیکن()]؛ پذیرش(بازیکنان)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn contextually_types_empty_array_field_initializers() {
        let source = "رده برنامه { عدد[] داده‌ها = []؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn contextually_types_empty_array_return_values() {
        let source = "همگانی عدد[] بساز() { بازگردان []؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_empty_array_without_an_explicit_inferred_type() {
        let source = "رده برنامه { تهی آغاز() { خودکار داده‌ها = []؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_empty_array_with_explicit_element_type() {
        let source = "رده برنامه { تهی آغاز() { عدد[] داده‌ها = []؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_nested_empty_arrays_with_explicit_element_types() {
        let source = "رده برنامه { تهی آغاز() { عدد[][] جدول = [[], []]؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn resolves_array_overloads_from_typed_arguments() {
        let source = "همگانی عدد گزینش(عدد[] مقدار) { بازگردان ۱؛ } همگانی عدد گزینش(رشته[] مقدار) { بازگردان ۲؛ } رده برنامه { تهی آغاز() { عدد[] داده‌ها = [۱، ۲]؛ عدد پاسخ = گزینش(داده‌ها)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_ambiguous_overloads_for_empty_array_literals() {
        let source = "همگانی تهی پردازش(عدد[] داده‌ها) {} همگانی تهی پردازش(رشته[] داده‌ها) {} رده برنامه { تهی آغاز() { پردازش([])؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_empty_array_arguments_when_parameter_type_is_known() {
        let source = "همگانی تهی پردازش(عدد[] داده‌ها) {} رده برنامه { تهی آغاز() { پردازش([])؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn contextually_types_array_literals_with_derived_elements() {
        let source = "رده موجود {} رده بازیکن: موجود {} رده برنامه { تهی آغاز() { موجود[] موجودات = [نو بازیکن()]؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_array_variable_covariance_even_after_literal_initialization() {
        let source = "رده موجود {} رده بازیکن: موجود {} رده برنامه { تهی آغاز() { بازیکن[] بازیکنان = [نو بازیکن()]؛ موجود[] موجودات = بازیکنان؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn propagates_array_types_through_fields_and_methods() {
        let source = "رده انبار { عدد[] داده‌ها؛ عدد[] دریافت() { بازگردان این.داده‌ها؛ } } رده برنامه { تهی آغاز() { انبار انبار_اصلی = نو انبار()؛ عدد[] مقادیر = انبار_اصلی.دریافت()؛ عدد[] داده‌ها = انبار_اصلی.داده‌ها؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn checks_array_parameters_and_return_types() {
        let source = "همگانی عدد[] نخست(عدد[] مقدار) { بازگردان مقدار؛ } رده برنامه { تهی آغاز() { عدد[] داده‌ها = [۱، ۲]؛ عدد[] نتیجه = نخست(داده‌ها)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn checks_multidimensional_array_types_and_indexing() {
        let source = "رده برنامه { تهی آغاز() { عدد[][] جدول = [[۱، ۲]، [۳، ۴]]؛ عدد[] ردیف = جدول[۰]؛ عدد خانه = جدول[۱][۰]؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_incompatible_array_element_assignment() {
        let source = "رده برنامه { تهی آغاز() { عدد[] داده‌ها = [۱، ۲]؛ داده‌ها[۰] = \"متن\"؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_void_array_element_types() {
        let source = "رده برنامه { تهی آغاز() { تهی[] مقادیر؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_floating_point_array_indexes() {
        let source = "رده برنامه { تهی آغاز() { عدد[] داده‌ها = [۱، ۲]؛ خودکار مقدار = داده‌ها[۱٫۵]؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_derived_values_where_base_types_are_expected() {
        let source = "رده موجود {} رده بازیکن: موجود {} همگانی تهی پذیرش(موجود مقدار) {} رده برنامه { تهی آغاز() { موجود هدف = نو بازیکن()؛ پذیرش(نو بازیکن())؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_base_values_where_derived_types_are_expected() {
        let source = "رده موجود {} رده بازیکن: موجود {} رده برنامه { تهی آغاز() { بازیکن هدف = نو موجود()؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn resolves_inherited_fields_and_methods() {
        let source = "رده موجود { عدد جان؛ عدد درمان(عدد مقدار) { بازگردان مقدار + ۱؛ } } رده بازیکن: موجود { تهی آغاز() { این.جان = درمان(۹۹)؛ چاپ(جان)؛ } }";
        assert!(compile_check(source).is_ok());
    }
    #[test]
    fn rejects_inheritance_when_base_constructor_requires_arguments() {
        let source = "رده پایه { پایه(عدد مقدار) {} } رده فرزند : پایه {}";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("سازندهٔ پایه"));
    }
    #[test]
    fn accepts_inheritance_with_parameterless_base_constructor() {
        let source = "رده پایه { پایه() {} } رده فرزند : پایه {}";
        assert!(compile_check(source).is_ok());
    }


    #[test]
    fn permits_external_base_classes_when_imported() {
        let source = "استفاده از engine؛ رده Player: Entity { تهی آغاز() { Move(); } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_unknown_base_classes() {
        let source = "رده بازیکن: ناشناخته {}";
        assert!(compile_check(source).is_err());
    }
    #[test]
    fn accepts_struct_implementation_of_multiple_interfaces() {
        let source = "پیمان خواندنی { عدد بخوان()؛ } پیمان نوشتنی { تهی بنویس(عدد مقدار)؛ } ساختار بافر پیاده‌سازی خواندنی، نوشتنی { عدد بخوان() { بازگردان ۴۲؛ } تهی بنویس(عدد مقدار) {} } تهی آغاز() { خواندنی مورد = نو بافر()؛ چاپ(مورد.بخوان())؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_recursive_struct_value_layouts() {
        let direct = "ساختار گره { گره بعدی؛ }";
        assert!(compile_check(direct).unwrap_err().message.contains("چرخهٔ بازگشتی"));
        let indirect = "ساختار الف { ب مقدار؛ } ساختار ب { الف مقدار؛ }";
        assert!(compile_check(indirect).unwrap_err().message.contains("چرخهٔ بازگشتی"));
    }

    #[test]
    fn accepts_struct_declarations_with_value_semantics() {
        let source = "ساختار جایگاه { عدد ایکس؛ } تهی آغاز() { جایگاه نقطه = نو جایگاه()؛ نقطه.ایکس = ۴۲؛ چاپ(نقطه.ایکس)؛ }";
        assert!(compile_check(source).is_ok());
    }
    #[test]
    fn accepts_interface_implementation_and_dispatch_through_interface_reference() {
        let source = "پیمان حرکت { عدد سرعت()؛ } رده بازیکن : حرکت { عدد سرعت() { بازگردان ۷؛ } } تهی آغاز() { حرکت مورد = نو بازیکن()؛ چاپ(مورد.سرعت())؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_class_missing_an_interface_method() {
        let source = "پیمان حرکت { تهی جابه‌جا()؛ } رده بازیکن : حرکت {}";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("پیاده‌سازی نکرده"));
    }

    #[test]
    fn rejects_interface_method_with_incompatible_signature() {
        let source = "پیمان حرکت { عدد سرعت(عدد مقدار)؛ } رده بازیکن : حرکت { عدد سرعت(رشته مقدار) { بازگردان ۱؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_interface_implementation_with_incompatible_return_type() {
        let source = "پیمان شناسه { عدد دریافت()؛ } رده بازیکن : شناسه { رشته دریافت() { بازگردان \"x\"؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_inherited_interface_contracts() {
        let source = "پیمان پایه { عدد اول()؛ } پیمان پیشرفته : پایه { عدد دوم()؛ } رده بازیکن : پیشرفته { عدد اول() { بازگردان ۱؛ } عدد دوم() { بازگردان ۲؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_multiple_interfaces_alongside_class_inheritance() {
        let source = "پیمان حرکت { عدد سرعت()؛ } پیمان حمله { تهی ضربه()؛ } رده موجودیت { تهی زنده() {} } رده بازیکن : موجودیت پیاده‌سازی حرکت، حمله { عدد سرعت() { بازگردان ۸؛ } تهی ضربه() {} } تهی آغاز() { حرکت الف = نو بازیکن()؛ حمله ب = نو بازیکن()؛ چاپ(الف.سرعت())؛ ب.ضربه()؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_non_interface_in_implements_clause() {
        let source = "رده پایه {} رده بازیکن پیاده‌سازی پایه {}";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("پیمان پیاده‌سازی کند"));
    }

    #[test]
    fn rejects_missing_method_from_second_interface() {
        let source = "پیمان اول { تهی الف()؛ } پیمان دوم { تهی ب()؛ } رده بازیکن پیاده‌سازی اول، دوم { تهی الف() {} }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("پیاده‌سازی نکرده"));
    }

    #[test]
    fn accepts_interface_implementation_inherited_from_base_class() {
        let source = "پیمان شناسه { عدد دریافت()؛ } رده پایه { عدد دریافت() { بازگردان ۹؛ } } رده بازیکن : پایه پیاده‌سازی شناسه {}";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn derived_class_inherits_interface_implementation_from_base_class() {
        let source = "پیمان شناسه { عدد دریافت()؛ } رده پایه پیاده‌سازی شناسه { عدد دریافت() { بازگردان ۴۲؛ } } رده فرزند : پایه {} تهی آغاز() { شناسه مورد = نو فرزند()؛ چاپ(مورد.دریافت())؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_transitive_interface_subtyping_for_assignment() {
        let source = "پیمان پایه { تهی اجرا()؛ } پیمان میانی : پایه {} پیمان نهایی : میانی {} رده بازیکن پیاده‌سازی نهایی { تهی اجرا() {} } تهی آغاز() { پایه مورد = نو بازیکن()؛ مورد.اجرا()؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_interface_property_contract_and_access_through_interface_reference() {
        let source = "پیمان مقدار { عدد ارزش { دریافت؛ گماردن؛ } } رده داده پیاده‌سازی مقدار { عدد ارزش { دریافت؛ گماردن؛ } } تهی آغاز() { مقدار مورد = نو داده()؛ مورد.ارزش = ۴۲؛ چاپ(مورد.ارزش)؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_class_missing_interface_property() {
        let source = "پیمان مقدار { عدد ارزش { دریافت؛ } } رده داده پیاده‌سازی مقدار {}";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("ویژگی «ارزش»"));
    }

    #[test]
    fn rejects_interface_property_missing_required_setter() {
        let source = "پیمان مقدار { عدد ارزش { دریافت؛ گماردن؛ } } رده داده پیاده‌سازی مقدار { عدد ارزش { دریافت؛ } }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("دسترسی‌گرهای موردنیاز"));
    }

    #[test]
    fn rejects_interface_property_type_mismatch() {
        let source = "پیمان مقدار { عدد ارزش { دریافت؛ } } رده داده پیاده‌سازی مقدار { رشته ارزش { دریافت؛ } }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("دسترسی‌گرهای موردنیاز"));
    }

    #[test]
    fn rejects_interface_extending_a_class() {
        let source = "رده پایه {} پیمان حرکت : پایه { تهی جابه‌جا()؛ }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_interface_instantiation() {
        let source = "پیمان حرکت { تهی جابه‌جا()؛ } تهی آغاز() { حرکت مورد = نو حرکت()؛ }";
        assert!(compile_check(source).is_err());
    }
    #[test]
    fn rejects_inheritance_cycles() {
        let source = "رده الف: ب {} رده ب: الف {}";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_break_outside_loop() {
        let source = "رده برنامه { تهی آغاز() { بشکن؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_continue_outside_loop() {
        let source = "رده برنامه { تهی آغاز() { ادامه؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_break_and_continue_inside_nested_loops() {
        let source = "رده برنامه { تهی آغاز() { تاوقتی (درست) { برای (;;) { بشکن؛ ادامه؛ } } } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn supports_nested_block_variable_shadowing() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار = ۱؛ { عدد شمار = ۲؛ چاپ(شمار)؛ } چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn scopes_unbraced_if_branch_variables() {
        let source = "رده برنامه { تهی آغاز() { اگر (درست) عدد محلی = ۱؛ چاپ(محلی)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn scopes_unbraced_loop_body_variables() {
        let source = "رده برنامه { تهی آغاز() { تاوقتی (نادرست) عدد محلی = ۱؛ چاپ(محلی)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn scopes_unbraced_for_body_variables() {
        let source = "رده برنامه { تهی آغاز() { برای (عدد شمار = ۰؛ شمار < ۱؛ شمار += ۱) عدد محلی = ۱؛ چاپ(محلی)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn permits_separate_unbraced_branch_local_variables() {
        let source = "رده برنامه { تهی آغاز() { اگر (درست) عدد محلی = ۱؛ وگرنه عدد محلی = ۲؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_reading_uninitialized_local_variables() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار؛ چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_local_variable_initialized_before_read() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار؛ شمار = ۵؛ چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_variable_initialized_on_only_one_if_branch() {
        let source = "رده برنامه { تهی آغاز(درست‌نما شرط) { عدد شمار؛ اگر (شرط) { شمار = ۱؛ } چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_variable_initialized_on_both_if_branches() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار؛ اگر (درست) { شمار = ۱؛ } وگرنه { شمار = ۲؛ } چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn does_not_assume_while_loop_executes() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار؛ تاوقتی (درست) { شمار = ۱؛ } چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn compound_assignment_reads_existing_value() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار؛ شمار += ۱؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn rejects_incompatible_persian_assignment() {
        let source = "رده برنامه { تهی آغاز() { رشته نام = ۱۲؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn short_circuit_and_does_not_guarantee_rhs_assignment() {
        let source = "رده برنامه { تهی آغاز() { درست‌نما پرچم = نادرست؛ عدد مقدار؛ پرچم && ((مقدار = ۱) > ۰)؛ چاپ(مقدار)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn short_circuit_or_does_not_guarantee_rhs_assignment() {
        let source = "رده برنامه { تهی آغاز() { درست‌نما پرچم = درست؛ عدد مقدار؛ پرچم || ((مقدار = ۱) > ۰)؛ چاپ(مقدار)؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn assignment_before_short_circuit_rhs_remains_definite() {
        let source = "رده برنامه { تهی آغاز() { عدد مقدار؛ ((مقدار = ۱) > ۰) && (مقدار > ۰)؛ چاپ(مقدار)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn short_circuit_rhs_still_checks_uninitialized_reads() {
        let source = "رده برنامه { تهی آغاز() { درست‌نما پرچم = درست؛ عدد مقدار؛ پرچم && (مقدار > ۰)؛ } }";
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
    fn recognizes_parenthesized_literal_true_loop_conditions() {
        let source = "همگانی عدد پاسخ() { تاوقتی (((درست))) { بازگردان ۱؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn recognizes_constant_true_if_as_a_guaranteed_return_path() {
        let source = "همگانی عدد پاسخ() { اگر (درست) بازگردان ۱؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn does_not_count_a_constant_false_return_branch() {
        let source = "همگانی عدد پاسخ() { اگر (نادرست) بازگردان ۱؛ }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn ignores_unreachable_breaks_in_constant_false_branches() {
        let source = "همگانی عدد پاسخ() { تاوقتی (درست) { اگر (نادرست) بشکن؛ ادامه؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn definite_assignment_uses_constant_true_if_branch() {
        let source = "تهی بررسی() { عدد مقدار؛ اگر (درست) مقدار = ۱؛ چاپ(مقدار)؛ }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn definite_assignment_ignores_constant_false_if_branch() {
        let source = "تهی بررسی() { عدد مقدار؛ اگر (نادرست) مقدار = ۱؛ چاپ(مقدار)؛ }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn accepts_non_void_functions_that_return_from_an_infinite_while_loop() {
        let source = "همگانی عدد پاسخ() { تاوقتی (درست) { بازگردان ۱؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_non_void_functions_that_diverge_in_an_infinite_for_loop() {
        let source = "همگانی عدد پاسخ() { برای (;;) { ادامه؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_infinite_loops_that_can_break_before_returning() {
        let source = "همگانی عدد پاسخ(درست‌نما شرط) { تاوقتی (درست) { اگر (شرط) بشکن؛ بازگردان ۱؛ } }";
        assert!(compile_check(source).is_err());
    }

    #[test]
    fn nested_loop_break_does_not_make_outer_infinite_loop_fall_through() {
        let source = "همگانی عدد پاسخ() { تاوقتی (درست) { تاوقتی (درست) { بشکن؛ } } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn accepts_english_infinite_loop_return_analysis() {
        let source = "public int answer() { while (true) { return 1; } }";
        assert!(compile_check(source).is_ok());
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
    #[test]
    fn ignores_returning_if_branch_when_checking_definite_assignment() {
        let source = "رده برنامه { تهی آغاز(درست‌نما شرط) { عدد شمار؛ اگر (شرط) { بازگردان؛ } وگرنه { شمار = ۱؛ } چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn ignores_returning_else_branch_when_checking_definite_assignment() {
        let source = "رده برنامه { تهی آغاز() { عدد شمار؛ اگر (درست) { شمار = ۱؛ } وگرنه { بازگردان؛ } چاپ(شمار)؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_this_in_top_level_functions() {
        let source = "عدد شناسه() { بازگردان this؛ }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("this"));
    }
    #[test]
    fn rejects_this_inside_static_methods() {
        let source = "رده برنامه { عدد جان؛ ایستا تهی صفرکن() { این.جان = ۱؛ } }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("this"));
    }
    #[test]
    fn rejects_unqualified_instance_fields_inside_static_methods() {
        let source = "رده برنامه { عدد جان؛ ایستا تهی صفرکن() { جان = ۱؛ } }";
        assert!(compile_check(source).is_err());
    }
    #[test]
    fn rejects_unqualified_class_method_calls_inside_static_methods() {
        let source = "رده برنامه { تهی اجرا() {} ایستا تهی آغاز() { اجرا()؛ } }";
        assert!(compile_check(source).is_err());
    }
    #[test]
    fn accepts_class_qualified_static_calls() {
        let source = "رده ابزار { ایستا تهی بازنشانی() {} } رده برنامه { تهی آغاز() { ابزار.بازنشانی()؛ } }";
        assert!(compile_check(source).is_ok());
    }
    #[test]
    fn rejects_static_methods_called_through_instances() {
        let source = "رده ابزار { ایستا تهی بازنشانی() {} } رده برنامه { تهی آغاز() { ابزار مورد = نو ابزار()؛ مورد.بازنشانی()؛ } }";
        assert!(compile_check(source).is_err());
    }


    #[test]
    fn accepts_this_inside_class_methods() {
        let source = "رده بازیکن { بازیکن خود() { بازگردان this؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_override_with_incompatible_return_type() {
        let source = "رده پایه { پایه بساز() { بازگردان this؛ } } رده فرزند : پایه { رشته بساز() { بازگردان \"اشتباه\"؛ } }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("بازنویسی‌شده"));
    }

    #[test]
    fn accepts_covariant_class_return_type_in_override() {
        let source = "رده پایه { پایه بساز() { بازگردان this؛ } } رده فرزند : پایه { فرزند بساز() { بازگردان this؛ } }";
        assert!(compile_check(source).is_ok());
    }

 
    #[test]
    fn branch_local_shadow_does_not_initialize_outer_variable_when_other_branch_returns() {
        let source = "تهی بررسی(درست‌نما شرط) { عدد مقدار؛ اگر (شرط) عدد مقدار = ۱؛ وگرنه بازگردان؛ چاپ(مقدار)؛ }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("پیش از مقداردهی"));
    }

    #[test]
    fn branch_assignment_to_outer_variable_remains_definite_when_other_branch_returns() {
        let source = "تهی بررسی(درست‌نما شرط) { عدد مقدار؛ اگر (شرط) مقدار = ۱؛ وگرنه بازگردان؛ چاپ(مقدار)؛ }";
        assert!(compile_check(source).is_ok());
    }
    #[test]
    fn accepts_unqualified_static_calls_inside_static_methods() {
        let source = "رده ابزار { ایستا عدد پایه() { بازگردان ۴۰؛ } ایستا عدد پاسخ() { بازگردان پایه() + ۲؛ } }";
        assert!(compile_check(source).is_ok());
    }

    #[test]
    fn rejects_mixing_static_and_instance_method_overloads() {
        let source = "رده ابزار { ایستا عدد تبدیل(عدد مقدار) { بازگردان مقدار؛ } عدد تبدیل(رشته مقدار) { بازگردان ۱؛ } }";
        let error = compile_check(source).unwrap_err();
        assert!(error.message.contains("باید از نظر ایستا"));
    }

    #[test]
    fn checks_conditional_expression_condition_and_branch_types() {
        assert!(compile_check("عدد گزینش(درست‌نما شرط) { بازگردان شرط؟ ۱ : ۲؛ }").is_ok());
        assert!(compile_check("دوریز گزینش(درست‌نما شرط) { بازگردان شرط؟ ۱ : 2.5؛ }").is_ok());
        let error = compile_check("عدد گزینش(درست‌نما شرط) { بازگردان شرط؟ ۱ : \"متن\"؛ }").unwrap_err();
        assert!(error.message.contains("سازگار"));
        let error = compile_check("عدد گزینش() { بازگردان ۱؟ ۲ : ۳؛ }").unwrap_err();
        assert!(error.message.contains("درست‌نما"));
    }

    #[test]
    fn checks_do_while_condition_and_allows_loop_control() {
        assert!(compile_check("تهی آغاز() { عدد شمار = ۰؛ انجام { شمار++؛ اگر (شمار < ۳) ادامه؛ } تاوقتی (شمار < ۵)؛ }").is_ok());
        let error = compile_check("تهی آغاز() { انجام { چاپ(۱)؛ } تاوقتی (۱)؛ }").unwrap_err();
        assert!(error.message.contains("درست‌نما"));
    }

    #[test]
    fn recognizes_do_while_as_a_guaranteed_first_iteration() {
        assert!(compile_check("عدد پاسخ() { انجام { بازگردان ۴۲؛ } تاوقتی (نادرست)؛ }").is_ok());
        assert!(compile_check("عدد پاسخ() { انجام { بازگردان ۴۲؛ } تاوقتی (درست)؛ }").is_ok());
    }

    #[test]
    fn accepts_integer_remainder_assignment_and_rejects_non_numeric_targets() {
        assert!(compile_check("تهی آغاز() { عدد مقدار = ۱۷؛ مقدار %= ۵؛ چاپ(مقدار)؛ }").is_ok());
        let error = compile_check("تهی آغاز() { رشته مقدار = \"رافوک\"؛ مقدار %= \"x\"؛ }").unwrap_err();
        assert!(error.message.contains("عملگر انتساب"));
    }

    #[test]
    fn rejects_increment_on_non_numeric_and_non_assignable_values() {
        assert!(compile_check("تهی آغاز() { رشته متن = \"x\"؛ متن++؛ }").unwrap_err().message.contains("گونه‌های عددی"));
        assert!(compile_check("تهی آغاز() { عدد مقدار = ۱؛ (مقدار + ۱)++؛ }").unwrap_err().message.contains("متغیر"));
    }

    #[test]
    fn accepts_based_integer_literals_in_integer_contexts() {
        assert!(compile_check("تهی آغاز() { عدد مقدار = 0xFF؛ چاپ(مقدار & 0b1010)؛ مقدار <<= 0o۲؛ }").is_ok());
    }

    #[test]
    fn accepts_integer_bitwise_operations_and_rejects_floats() {
        assert!(compile_check("تهی آغاز() { عدد مقدار = (۵ & ۳) | (۱ << ۲)؛ مقدار ^= ۱؛ }").is_ok());
        let error = compile_check("تهی آغاز() { اعشاری مقدار = ۱٫۵؛ چاپ(مقدار & ۱)؛ }").unwrap_err();
        assert!(error.message.contains("عدد صحیح"));
        let error = compile_check("تهی آغاز() { عدد مقدار = ۱؛ مقدار <<= ۱٫۵؛ }").unwrap_err();
        assert!(error.message.contains("عدد صحیح"));
    }

}
