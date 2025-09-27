use dictionary::options_types;

#[test]
fn options_types_values() {
    assert_eq!(options_types::OptionType::CALL, 'c');
    assert_eq!(options_types::OptionType::PUT, 'p');
}

#[test]
fn options_style_values() {
    assert_eq!(options_types::OptionsStyle::AMERICAN, 'a');
    assert_eq!(options_types::OptionsStyle::EUROPEAN, 'e');
}

#[test]
fn options_price_status() {
    assert_eq!(options_types::OptionsPriceStatus::ATM.to_string(), "atm1");
    assert_eq!(options_types::OptionsPriceStatus::ITM, "itm");
}
