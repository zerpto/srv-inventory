/// What reference-data filled in from the region tree. An empty string means
/// the tree has nothing for that level.
#[derive(Debug, Default, Clone)]
pub struct Resolved {
    pub country: String,
    pub province: String,
    pub district: String,
    pub sub_district: String,
    pub village: String,
    pub postal_code: String,
}
