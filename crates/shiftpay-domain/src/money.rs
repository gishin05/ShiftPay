use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use crate::error::{DomainError, DomainResult};

/// User-configurable currency metadata. Never hardcodes a single currency or rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrencyConfig {
    pub code: String,
    pub symbol: String,
    pub minor_units: u32,
}

impl CurrencyConfig {
    pub fn new(
        code: impl Into<String>,
        symbol: impl Into<String>,
        minor_units: u32,
    ) -> DomainResult<Self> {
        let code = code.into().trim().to_uppercase();
        let symbol = symbol.into().trim().to_string();

        if code.is_empty() || code.len() > 8 {
            return Err(DomainError::Validation(
                "Currency code must be 1 to 8 characters".into(),
            ));
        }
        if symbol.is_empty() || symbol.len() > 8 {
            return Err(DomainError::Validation(
                "Currency symbol must be 1 to 8 characters".into(),
            ));
        }
        if minor_units > 4 {
            return Err(DomainError::Validation(
                "Currency decimal places must be between 0 and 4".into(),
            ));
        }

        Ok(Self {
            code,
            symbol,
            minor_units,
        })
    }

    /// Curated presets for user selection during onboarding or profile creation.
    pub fn presets() -> Vec<CurrencyConfig> {
        vec![
            CurrencyConfig {
                code: "PHP".into(),
                symbol: "₱".into(),
                minor_units: 2,
            },
            CurrencyConfig {
                code: "USD".into(),
                symbol: "$".into(),
                minor_units: 2,
            },
            CurrencyConfig {
                code: "EUR".into(),
                symbol: "€".into(),
                minor_units: 2,
            },
            CurrencyConfig {
                code: "GBP".into(),
                symbol: "£".into(),
                minor_units: 2,
            },
            CurrencyConfig {
                code: "JPY".into(),
                symbol: "¥".into(),
                minor_units: 0,
            },
            CurrencyConfig {
                code: "AUD".into(),
                symbol: "A$".into(),
                minor_units: 2,
            },
            CurrencyConfig {
                code: "CAD".into(),
                symbol: "C$".into(),
                minor_units: 2,
            },
            CurrencyConfig {
                code: "SGD".into(),
                symbol: "S$".into(),
                minor_units: 2,
            },
        ]
    }
}

/// Standard payroll half-up rounding to the currency's minor_units.
pub fn round_money(amount: Decimal, currency: &CurrencyConfig) -> Decimal {
    amount.round_dp_with_strategy(currency.minor_units, RoundingStrategy::MidpointAwayFromZero)
}

/// Formats a Decimal monetary value with thousands separators and exact minor_units.
pub fn format_money(amount: Decimal, currency: &CurrencyConfig) -> String {
    let rounded = round_money(amount, currency);
    let is_negative = rounded.is_sign_negative() && !rounded.is_zero();
    let abs = rounded.abs();

    let scale = currency.minor_units;
    let formatted_abs = format!("{:.1$}", abs, scale as usize);

    let (int_part, frac_part) = match formatted_abs.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (formatted_abs.as_str(), None),
    };

    let mut with_commas = String::with_capacity(int_part.len() + 4);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    let int_formatted: String = with_commas.chars().rev().collect();

    let sign = if is_negative { "-" } else { "" };
    match frac_part {
        Some(f) if scale > 0 => format!("{}{}{}.{}", sign, currency.symbol, int_formatted, f),
        _ => format!("{}{}{}", sign, currency.symbol, int_formatted),
    }
}
