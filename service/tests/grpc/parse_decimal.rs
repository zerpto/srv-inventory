use zerpto_inventory::grpc::parse_decimal::parse_decimal;

#[test]
fn decimals_are_read_as_the_contracts_write_them() {
    let read = |text: &str, scale: u32, signed: bool| {
        parse_decimal(text, scale, signed).map(|value| value.to_string())
    };
    assert_eq!(read("60.00", 2, true).as_deref(), Some("60.00"));
    assert_eq!(read("-30.5", 2, true).as_deref(), Some("-30.5"));
    assert_eq!(read("7", 2, false).as_deref(), Some("7"));
    assert_eq!(read("12.3456", 4, false).as_deref(), Some("12.3456"));
    // Extra decimals are accepted only when they are zeros.
    assert!(read("1.230", 2, false).is_some());
    assert!(read("1.234", 2, false).is_none());
    assert!(read("-1.00", 2, false).is_none());
    for text in [
        "", "-", ".5", "5.", "+5", "1e3", " 5", "5 ", "a", "1.2.3", "--1",
    ] {
        assert!(read(text, 2, true).is_none(), "{text:?}");
    }
}
