use serde::Serialize;
use serde_json::Value;

/// One condition of a search: a field, how to compare it, and the value to compare with.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Criterion {
    /// The field to search in, such as `name_1`. Each operation's documentation lists the
    /// fields it can search.
    pub field: String,
    /// The value to compare the field with.
    pub value: Value,
    /// How to compare: `=`, `!=`, `>`, `<`, `>=`, `<=`, `like`, `not_like`, `is_null`,
    /// `not_null`, `in`, or `not_in`.
    pub criteria: String,
}

/// The conditions of a search. A result matches all of them.
///
/// ```
/// use bexio::Search;
///
/// let search = Search::new().equal("name_1", "Meyer").greater_than("nr", 10);
///
/// assert_eq!(search.criteria().len(), 2);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Search(Vec<Criterion>);

impl Search {
    /// A search without conditions yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a condition with any of bexio's comparisons.
    pub fn criterion(mut self, field: &str, criteria: &str, value: impl Into<Value>) -> Self {
        self.0.push(Criterion {
            field: field.to_owned(),
            value: value.into(),
            criteria: criteria.to_owned(),
        });
        self
    }

    /// The field is exactly the value.
    pub fn equal(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, "=", value)
    }

    /// The field is anything but the value.
    pub fn not_equal(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, "!=", value)
    }

    /// The field is greater than the value.
    pub fn greater_than(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, ">", value)
    }

    /// The field is the value or greater.
    pub fn greater_or_equal(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, ">=", value)
    }

    /// The field is less than the value.
    pub fn less_than(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, "<", value)
    }

    /// The field is the value or less.
    pub fn less_or_equal(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, "<=", value)
    }

    /// The field contains the value. This is what bexio does when no comparison is named.
    pub fn like(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, "like", value)
    }

    /// The field doesn't contain the value.
    pub fn not_like(self, field: &str, value: impl Into<Value>) -> Self {
        self.criterion(field, "not_like", value)
    }

    /// The field has no value.
    pub fn is_null(self, field: &str) -> Self {
        self.criterion(field, "is_null", Value::Null)
    }

    /// The field has a value.
    pub fn not_null(self, field: &str) -> Self {
        self.criterion(field, "not_null", Value::Null)
    }

    /// The field is one of the values.
    pub fn one_of<V: Into<Value>>(self, field: &str, values: impl IntoIterator<Item = V>) -> Self {
        let values: Vec<Value> = values.into_iter().map(Into::into).collect();
        self.criterion(field, "in", values)
    }

    /// The field is none of the values.
    pub fn none_of<V: Into<Value>>(self, field: &str, values: impl IntoIterator<Item = V>) -> Self {
        let values: Vec<Value> = values.into_iter().map(Into::into).collect();
        self.criterion(field, "not_in", values)
    }

    /// The conditions, as bexio reads them.
    pub fn criteria(&self) -> &[Criterion] {
        &self.0
    }
}

impl Serialize for Search {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}
