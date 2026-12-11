//! The framework's rules with Laravel's messages in the request's language (ideas/007). Input structs add their rules
//! in `ValidatesRequest::rules` through these, and name each field with `attribute`, so the framework fills in
//! `:attribute` as Laravel did.

use laravel::validation::{InvalidInput, Rule};

use crate::support::lang::{get, replace, t};

pub fn required() -> Rule {
    Rule::required().message(t("validation.required"))
}

pub fn min_length(min: usize) -> Rule {
    Rule::min_length(min).message(t("validation.min.string"))
}

pub fn confirmed() -> Rule {
    Rule::confirmed().message(t("validation.confirmed"))
}

pub fn current_password() -> Rule {
    Rule::current_password().message(t("validation.current_password"))
}

/// Laravel's `Rule::enum`: a value of the enum, by its serde name.
pub fn enum_value<'a>(values: impl IntoIterator<Item = &'a str>) -> Rule {
    Rule::one_of(values).message(t("validation.enum"))
}

/// Laravel's `in`.
pub fn one_of<'a>(values: impl IntoIterator<Item = &'a str>) -> Rule {
    Rule::one_of(values).message(t("validation.in"))
}

/// A field's name in messages, as Laravel chose it: the shared list in `validation.attributes`, or the field's name
/// with spaces.
pub fn attribute(field: &str) -> String {
    get(&format!("validation.attributes.{field}")).unwrap_or_else(|| field.replace('_', " "))
}

/// The same, with a form's own list of names first, such as `core.user`.
pub fn attribute_in(names: &str, field: &str) -> String {
    get(&format!("{names}.{field}")).unwrap_or_else(|| attribute(field))
}

/// The errors as Laravel's message bag kept them: a field's same message only once, as when `enum` and `in` word it
/// alike.
pub fn without_repeats(invalid: &InvalidInput) -> InvalidInput {
    let mut errors = InvalidInput::new();
    for (field, messages) in invalid.errors() {
        for (index, message) in messages.iter().enumerate() {
            if !messages[..index].contains(message) {
                errors.add(field, message);
            }
        }
    }

    errors
}

/// Laravel's 422 message: the first message, then how many more, in the request's language. The framework words the
/// count in English.
pub fn summary(invalid: &InvalidInput) -> Option<String> {
    let mut messages = invalid.errors().values().flatten();
    let first = messages.next()?;
    let more = messages.count();
    if more == 0 {
        return Some(first.clone());
    }

    let key = if more == 1 {
        "(and :count more error)"
    } else {
        "(and :count more errors)"
    };
    // PHP's plural rules didn't know sr_Cyrl, so Serbian always took the first form...
    let words = t(key);
    let words = words.split('|').next().unwrap_or_default();

    Some(format!("{first} {}", replace(words, &[("count", &more.to_string())])))
}
