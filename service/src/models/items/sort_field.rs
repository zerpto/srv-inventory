/// What a list of items can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    Sku,
    Name,
    CreatedAt,
}
