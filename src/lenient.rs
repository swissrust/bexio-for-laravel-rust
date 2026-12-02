//! Deserializers that accept what bexio sends where its documentation says something else: a
//! number as text, an ID as a number in one endpoint and as text in the next, `0` and `1` for a
//! boolean. Reading leniently is what keeps a documented type from failing on real data.

use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// An integer, from a number or from text that holds one.
pub fn integer<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|float| float as i64)),
        Value::String(text) => text.trim().parse().ok(),
        Value::Bool(flag) => Some(i64::from(flag)),
        _ => None,
    })
}

/// A number, from a number or from text that holds one.
pub fn number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f64>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    })
}

/// Text, from text, a number, or a boolean.
pub fn text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::String(text) => Some(text),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    })
}

/// A boolean, from a boolean, `0` or `1`, or the text of either.
pub fn boolean<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<bool>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::Bool(flag) => Some(flag),
        Value::Number(number) => number.as_f64().map(|number| number != 0.0),
        Value::String(text) => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" | "" => Some(false),
            _ => None,
        },
        _ => None,
    })
}

/// A list or a nested value of a documented type. When bexio sends something else in its
/// place, such as `[]` for an empty object, the field is `None` instead of failing the whole
/// answer.
pub fn nested<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    let value = Value::deserialize(deserializer)?;

    Ok(serde_json::from_value(value).ok())
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    #[derive(Deserialize)]
    struct Sample {
        #[serde(default, deserialize_with = "super::integer")]
        id: Option<i64>,
        #[serde(default, deserialize_with = "super::number")]
        total: Option<f64>,
        #[serde(default, deserialize_with = "super::text")]
        nr: Option<String>,
        #[serde(default, deserialize_with = "super::boolean")]
        is_lead: Option<bool>,
        #[serde(default, deserialize_with = "super::nested")]
        taxs: Option<Vec<Tax>>,
    }

    #[derive(Deserialize)]
    struct Tax {
        #[serde(default, deserialize_with = "super::number")]
        value: Option<f64>,
    }

    #[test]
    fn values_are_read_in_whatever_form_they_come() {
        let sample: Sample = serde_json::from_value(json!({
            "id": "42", "total": "17.800000", "nr": 1007, "is_lead": 1, "taxs": [{ "value": "8.1" }],
        }))
        .expect("readable");

        assert_eq!(sample.id, Some(42));
        assert_eq!(sample.total, Some(17.8));
        assert_eq!(sample.nr.as_deref(), Some("1007"));
        assert_eq!(sample.is_lead, Some(true));
        assert_eq!(sample.taxs.and_then(|taxs| taxs[0].value), Some(8.1));
    }

    #[test]
    fn missing_null_and_unexpected_values_are_none() {
        let sample: Sample =
            serde_json::from_value(json!({ "id": null, "total": {}, "taxs": "none" }))
                .expect("readable");

        assert_eq!(sample.id, None);
        assert_eq!(sample.total, None);
        assert_eq!(sample.nr, None);
        assert_eq!(sample.is_lead, None);
        assert!(sample.taxs.is_none());
    }
}
