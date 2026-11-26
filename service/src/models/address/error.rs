/// Why an address was refused. Each is an outcome of the reference-data check.
#[derive(Debug, PartialEq, Eq)]
pub enum AddressError {
    UnknownRegion,
    RegionRequired,
    RegionTooShallow,
    CountryRequired,
}
