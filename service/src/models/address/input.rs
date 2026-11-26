use uuid::Uuid;

/// An address as the client sends it, already checked for shape.
#[derive(Debug, Default, Clone)]
pub struct AddressInput {
    pub region_id: Option<Uuid>,
    pub line1: Option<String>,
    pub line2: Option<String>,
    pub country: Option<String>,
    pub province: Option<String>,
    pub district: Option<String>,
    pub sub_district: Option<String>,
    pub village: Option<String>,
    pub postal_code: Option<String>,
}
