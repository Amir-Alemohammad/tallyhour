use rust_decimal::Decimal;

use crate::constants::MAX_DECIMAL_PLACES;
use crate::types::CoreError;

const DECIMAL_BASE: i128 = 10;

/// An exact fraction of two `i128`s, always normalized (gcd 1, denominator > 0).
/// Every operation is checked: overflow and division by zero are errors, never panics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    numerator: i128,
    denominator: i128,
}

impl Ratio {
    pub fn from_int(value: i64) -> Ratio {
        Ratio {
            numerator: i128::from(value),
            denominator: 1,
        }
    }

    pub fn from_decimal(value: Decimal) -> Ratio {
        let scale_factor = DECIMAL_BASE.pow(value.scale());
        Self::normalized(value.mantissa(), scale_factor)
            .expect("a decimal's scale factor is positive and its mantissa is within i128")
    }

    pub fn is_zero(&self) -> bool {
        self.numerator == 0
    }

    pub fn checked_add(self, other: Ratio) -> Result<Ratio, CoreError> {
        // Work over the lcm of the denominators rather than their product.
        let divisor = Self::gcd(self.denominator as u128, other.denominator as u128) as i128;
        let other_scale = other.denominator / divisor;
        let self_scale = self.denominator / divisor;
        let numerator = self
            .cross(other_scale)?
            .checked_add(other.cross(self_scale)?)
            .ok_or(CoreError::ArithmeticOverflow)?;
        let denominator = self
            .denominator
            .checked_mul(other_scale)
            .ok_or(CoreError::ArithmeticOverflow)?;
        Self::normalized(numerator, denominator)
    }

    pub fn checked_sub(self, other: Ratio) -> Result<Ratio, CoreError> {
        self.checked_add(other.negated()?)
    }

    pub fn checked_mul(self, other: Ratio) -> Result<Ratio, CoreError> {
        // Cross-reduce first to keep intermediate values small.
        let left = Self::normalized(self.numerator, other.denominator)?;
        let right = Self::normalized(other.numerator, self.denominator)?;
        Self::normalized(
            left.numerator
                .checked_mul(right.numerator)
                .ok_or(CoreError::ArithmeticOverflow)?,
            left.denominator
                .checked_mul(right.denominator)
                .ok_or(CoreError::ArithmeticOverflow)?,
        )
    }

    pub fn checked_div(self, other: Ratio) -> Result<Ratio, CoreError> {
        if other.is_zero() {
            return Err(CoreError::ArithmeticOverflow);
        }
        self.checked_mul(Self::normalized(other.denominator, other.numerator)?)
    }

    pub fn min(self, other: Ratio) -> Result<Ratio, CoreError> {
        Ok(if self.checked_sub(other)?.numerator <= 0 {
            self
        } else {
            other
        })
    }

    pub fn max(self, other: Ratio) -> Result<Ratio, CoreError> {
        Ok(if self.checked_sub(other)?.numerator >= 0 {
            self
        } else {
            other
        })
    }

    /// Rounds half away from zero to `dp` decimals using integer arithmetic only.
    pub fn round_to_decimal(&self, dp: u32) -> Result<Decimal, CoreError> {
        if dp > MAX_DECIMAL_PLACES {
            return Err(CoreError::ArithmeticOverflow);
        }
        let scaled = self
            .numerator
            .unsigned_abs()
            .checked_mul(DECIMAL_BASE.pow(dp) as u128)
            .ok_or(CoreError::ArithmeticOverflow)?;
        let denominator = self.denominator as u128;
        let (quotient, remainder) = (scaled / denominator, scaled % denominator);
        let rounded = if remainder >= denominator - remainder {
            quotient + 1
        } else {
            quotient
        };
        let magnitude = i128::try_from(rounded).map_err(|_| CoreError::ArithmeticOverflow)?;
        let signed = if self.numerator < 0 {
            -magnitude
        } else {
            magnitude
        };
        Decimal::try_from_i128_with_scale(signed, dp).map_err(|_| CoreError::ArithmeticOverflow)
    }

    /// Nearest `Decimal` for display; saturates when out of range. Not for money rounding.
    pub fn to_decimal(&self) -> Decimal {
        let saturated = if self.numerator < 0 {
            Decimal::MIN
        } else {
            Decimal::MAX
        };
        match (
            Decimal::try_from_i128_with_scale(self.numerator, 0),
            Decimal::try_from_i128_with_scale(self.denominator, 0),
        ) {
            (Ok(numerator), Ok(denominator)) => {
                numerator.checked_div(denominator).unwrap_or(saturated)
            }
            _ => saturated,
        }
    }

    fn negated(self) -> Result<Ratio, CoreError> {
        Ok(Ratio {
            numerator: self
                .numerator
                .checked_neg()
                .ok_or(CoreError::ArithmeticOverflow)?,
            denominator: self.denominator,
        })
    }

    fn cross(self, other_denominator: i128) -> Result<i128, CoreError> {
        self.numerator
            .checked_mul(other_denominator)
            .ok_or(CoreError::ArithmeticOverflow)
    }

    fn normalized(numerator: i128, denominator: i128) -> Result<Ratio, CoreError> {
        if denominator == 0 || numerator == i128::MIN || denominator == i128::MIN {
            return Err(CoreError::ArithmeticOverflow);
        }
        let sign = if denominator < 0 { -1 } else { 1 };
        let divisor = Self::gcd(numerator.unsigned_abs(), denominator.unsigned_abs()) as i128;
        Ok(Ratio {
            numerator: sign * (numerator / divisor),
            denominator: sign * (denominator / divisor),
        })
    }

    fn gcd(mut a: u128, mut b: u128) -> u128 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.max(1)
    }
}
