use uuid::Uuid;

/// Reads a plain UUID from a request field; `None` for anything else, which
/// can name no record (a prefixed API id included: prefixes are HTTP only).
#[must_use]
pub fn parse_id(value: &str) -> Option<Uuid> {
    Uuid::try_parse(value.trim()).ok()
}
