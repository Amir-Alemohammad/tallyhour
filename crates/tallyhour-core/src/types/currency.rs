use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    Usd,
    Eur,
    Irt,
}

impl Currency {
    pub fn decimals(&self) -> u32 {
        match self {
            Currency::Usd | Currency::Eur => 2,
            Currency::Irt => 0,
        }
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Currency::Usd => "$",
            Currency::Eur => "€",
            Currency::Irt => "IRT",
        }
    }

    /// True when the symbol follows the number (`187,137,931 IRT`).
    pub fn symbol_after(&self) -> bool {
        matches!(self, Currency::Irt)
    }

    pub fn code(&self) -> &'static str {
        match self {
            Currency::Usd => "USD",
            Currency::Eur => "EUR",
            Currency::Irt => "IRT",
        }
    }
}
