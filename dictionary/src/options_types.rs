#![doc = "Option types dictionaries"]


#[non_exhaustive]
#[doc = "Option Type values: call or put"]
pub struct OptionType;

impl OptionType {
    pub const CALL: char = 'c';
    pub const PUT: char = 'p';
}

#[non_exhaustive]
#[doc = "Option Style values, like american, europen"]
pub struct OptionsStyle;

impl OptionsStyle {
    pub const AMERICAN: char = 'a';
    pub const EUROPEAN: char = 'e';
}

#[non_exhaustive]
#[doc = "Option in at or out money status"]
pub struct OptionsPriceStatus;

impl OptionsPriceStatus {
    pub const ATM: &str = "atm";
    pub const ITM: &str = "itm";
    pub const OTM: &str = "otm";
}
