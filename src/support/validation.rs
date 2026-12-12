//! The framework's rules with Laravel's messages in the request's language (ideas/007). Input structs add their rules
//! in `ValidatesRequest::rules` through these, and name each field with `attribute`, so the framework fills in
//! `:attribute` as Laravel did.

use laravel::time::civil::Date;
use laravel::validation::{
    Exists, Field, InputValue, InvalidInput, Message, Rule, RuleError, Rules, ValidationError, ValidationRule,
};

use crate::support::lang::{get, replace, t};
use crate::support::search_text;

pub fn required() -> Rule {
    Rule::required().message(t("validation.required"))
}

pub fn min_length(min: usize) -> Rule {
    Rule::min_length(min).message(t("validation.min.string"))
}

pub fn max_length(max: usize) -> Rule {
    Rule::max_length(max).message(t("validation.max.string"))
}

pub fn email() -> Rule {
    Rule::email().message(t("validation.email"))
}

pub fn digits(count: usize) -> Rule {
    Rule::digits(count).message(t("validation.digits"))
}

/// Laravel's `integer`, `min` and `max` for numbers written as text, such as a query string's.
pub fn integer() -> Rule {
    Rule::custom(Integer::Any).message(t("validation.integer"))
}

pub fn at_least(min: i64) -> Rule {
    Rule::custom(Integer::AtLeast(min)).message(t("validation.min.numeric"))
}

pub fn at_most(max: i64) -> Rule {
    Rule::custom(Integer::AtMost(max)).message(t("validation.max.numeric"))
}

pub fn string() -> Rule {
    Rule::string().message(t("validation.string"))
}

pub fn min_items(min: usize) -> Rule {
    Rule::min_items(min).message(t("validation.min.array"))
}

pub fn max_items(max: usize) -> Rule {
    Rule::max_items(max).message(t("validation.max.array"))
}

pub fn exists(rule: Exists) -> Exists {
    rule.message(t("validation.exists"))
}

/// Laravel's `numeric`: a JSON number, or text that PHP's `is_numeric` accepts.
pub fn numeric() -> Rule {
    Rule::custom(Value::Numeric).message(t("validation.numeric"))
}

/// Laravel's `boolean`: `true`, `false`, `1`, `0`, `"1"` or `"0"`.
pub fn boolean() -> Rule {
    Rule::custom(Value::Boolean).message(t("validation.boolean"))
}

/// Laravel's `date_format:Y-m-d`.
pub fn date() -> Rule {
    Rule::custom(Value::Date).message(t("validation.date_format"))
}

/// A name nobody else in the list has, compared as search compares text, as the PHP version's `UniqueName` did:
/// "Бушилица", "Bušilica" and "busilica" are the same name.
pub fn unique_name<'a>(others: impl IntoIterator<Item = &'a str>) -> Rule {
    let taken = others
        .into_iter()
        .map(|name| search_text::normalize([Some(name)]))
        .collect();

    Rule::custom(Value::UniqueName(taken)).message(t("validation.unique"))
}

/// Laravel's `distinct`, for each item of a list.
pub fn distinct() -> Rule {
    Rule::custom(Value::Distinct { ignoring_case: false }).message(t("validation.distinct"))
}

/// Laravel's `distinct:ignore_case`.
pub fn distinct_ignoring_case() -> Rule {
    Rule::custom(Value::Distinct { ignoring_case: true }).message(t("validation.distinct"))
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

/// Names each field in messages.
pub fn labels(rules: Rules, fields: &[&str]) -> Rules {
    fields
        .iter()
        .fold(rules, |rules, field| rules.label(*field, attribute(field)))
}

/// The same, with a form's own list of names first, as a form request's `attributes()` gave them.
pub fn labels_in(rules: Rules, names: &str, fields: &[&str]) -> Rules {
    fields
        .iter()
        .fold(rules, |rules, field| rules.label(*field, attribute_in(names, field)))
}

/// Checks a query string as PHP's `$request->validate` did, where the framework's `Query` would drop a bad value.
pub async fn check_query(query: &impl serde::Serialize, rules: Rules) -> laravel::Result<()> {
    let serde_json::Value::Object(mut input) = serde_json::to_value(query)? else {
        unreachable!("a query struct serializes as an object");
    };
    input.retain(|_, value| !value.is_null());

    match rules.validate(&input).await {
        Ok(()) => Ok(()),
        Err(ValidationError::Invalid(errors)) => Err(errors.into()),
        Err(ValidationError::Failed(error)) => Err(error),
    }
}

enum Integer {
    Any,
    AtLeast(i64),
    AtMost(i64),
}

impl ValidationRule for Integer {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(number) = field
            .value
            .and_then(|value| value.as_str())
            .map(|text| text.trim().parse::<i64>())
        else {
            return Ok(());
        };

        match (self, number) {
            (Self::Any, Err(_)) => Err(field.reject(":attribute")),
            (Self::AtLeast(min), Ok(number)) if number < *min => {
                Err(field.reject(Message::new(":attribute").with("min", min.to_string())))
            }
            (Self::AtMost(max), Ok(number)) if number > *max => {
                Err(field.reject(Message::new(":attribute").with("max", max.to_string())))
            }
            _ => Ok(()),
        }
    }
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

enum Value {
    Numeric,
    Boolean,
    Date,
    UniqueName(Vec<String>),
    Distinct { ignoring_case: bool },
}

impl ValidationRule for Value {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value else {
            return Ok(());
        };

        let valid = match self {
            Self::Numeric => is_numeric(value),
            Self::Boolean => {
                matches!(value, InputValue::Bool(_))
                    || value
                        .as_number()
                        .and_then(|number| number.as_i64())
                        .is_some_and(|number| number == 0 || number == 1)
                    || value.as_str().is_some_and(|text| text == "0" || text == "1")
            }
            Self::Date => value
                .as_str()
                .is_some_and(|text| text.parse::<Date>().is_ok_and(|date| date.to_string() == text)),
            Self::UniqueName(taken) => value
                .as_str()
                .is_none_or(|name| !taken.contains(&search_text::normalize([Some(name)]))),
            Self::Distinct { ignoring_case } => !repeats_another_item(field, *ignoring_case),
        };

        if valid {
            return Ok(());
        }

        Err(field.reject(Message::new(":attribute").with("format", "Y-m-d")))
    }
}

fn is_numeric(value: &InputValue) -> bool {
    if value.as_number().is_some() {
        return true;
    }

    let Some(text) = value.as_str() else {
        return false;
    };
    let text = text.trim_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);

    !text.is_empty()
        && text
            .chars()
            .all(|char| char.is_ascii_digit() || matches!(char, '+' | '-' | '.' | 'e' | 'E'))
        && text.parse::<f64>().is_ok_and(f64::is_finite)
}

/// Another item of the same list with the same value, or the same text in another case.
fn repeats_another_item(field: &Field<'_>, ignoring_case: bool) -> bool {
    let (Some((list, index)), Some(value)) = (field.name.rsplit_once('.'), field.value) else {
        return false;
    };
    let Ok(index) = index.parse::<usize>() else {
        return false;
    };
    let items = list
        .split('.')
        .try_fold(None::<&InputValue>, |parent, segment| match parent {
            None => field.input.get(segment).map(Some),
            Some(parent) => parent.get(segment).map(Some),
        })
        .flatten()
        .and_then(InputValue::as_array)
        .unwrap_or_default();
    let same = |item: &InputValue| match (item.as_str(), value.as_str()) {
        (Some(item), Some(text)) if ignoring_case => item.to_lowercase() == text.to_lowercase(),
        (Some(item), Some(text)) => item == text,
        _ => match (item.as_number(), value.as_number()) {
            (Some(item), Some(number)) => item.as_str() == number.as_str(),
            _ => false,
        },
    };

    items
        .iter()
        .enumerate()
        .any(|(other, item)| other != index && !item.is_null() && same(item))
}
