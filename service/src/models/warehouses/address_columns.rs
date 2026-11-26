//! The address columns of a warehouse.

use sea_orm::ActiveValue;

use crate::models::{
    _entities::warehouses::{ActiveModel, Model},
    address::Address,
};

impl Model {
    /// The address, if one has been set (a stored address always has a
    /// country).
    #[must_use]
    pub fn address(&self) -> Option<Address> {
        self.country.as_ref()?;
        Some(Address {
            region_id: self.region_id,
            line1: self.line1.clone(),
            line2: self.line2.clone(),
            country: self.country.clone(),
            province: self.province.clone(),
            district: self.district.clone(),
            sub_district: self.sub_district.clone(),
            village: self.village.clone(),
            postal_code: self.postal_code.clone(),
        })
    }
}

impl ActiveModel {
    /// Replaces the whole address with a checked one.
    pub(super) fn set_address(&mut self, address: Address) {
        self.region_id = ActiveValue::set(address.region_id);
        self.line1 = ActiveValue::set(address.line1);
        self.line2 = ActiveValue::set(address.line2);
        self.country = ActiveValue::set(address.country);
        self.province = ActiveValue::set(address.province);
        self.district = ActiveValue::set(address.district);
        self.sub_district = ActiveValue::set(address.sub_district);
        self.village = ActiveValue::set(address.village);
        self.postal_code = ActiveValue::set(address.postal_code);
    }
}
