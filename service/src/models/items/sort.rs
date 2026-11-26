use super::SortField;

/// `?sort=`: a field, with `-` in front for descending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub field: SortField,
    pub descending: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Self {
            field: SortField::Sku,
            descending: false,
        }
    }
}

impl Sort {
    /// The order `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let (descending, name) = value
            .strip_prefix('-')
            .map_or((false, value), |name| (true, name));
        let field = match name {
            "sku" => SortField::Sku,
            "name" => SortField::Name,
            "created_at" => SortField::CreatedAt,
            _ => return None,
        };
        Some(Self { field, descending })
    }
}
