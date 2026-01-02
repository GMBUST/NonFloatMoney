use std::{fmt::Display, ops::{Add, Sub}};

type CentsDataType = u8;
type MainMoneyUnitDataType = i64;

const CENTS_UPPER_LIMIT_VALUE: i64 = 100;
const CENTS_UPPER_LIMIT_VALUE_CONV: u8 = 100;

/// Structure that represents money
/// 
#[derive(PartialEq, Eq)]
pub struct NFMoney {
    formatted_money_value: MainMoneyUnitDataType,
}

impl NFMoney {
    pub fn new(main_units: MainMoneyUnitDataType, cents: CentsDataType) -> Self {
        let mut formatted_money_value = main_units * CENTS_UPPER_LIMIT_VALUE;
        formatted_money_value += if main_units > 0 {
            (cents as i64) % CENTS_UPPER_LIMIT_VALUE
        } else {
            -((cents as i64) % CENTS_UPPER_LIMIT_VALUE)
        };
        NFMoney { formatted_money_value }
    }

    pub fn get_value(&self) -> (MainMoneyUnitDataType, CentsDataType) {
        let main_units = self.get_main_units();
        let cents = self.get_cents();
        (main_units, cents)
    }
}

/// Private functions
/// 
impl NFMoney {
    fn get_cents(&self) -> u8 {
        let abs_fmt_value = self.formatted_money_value.abs();
        (abs_fmt_value % CENTS_UPPER_LIMIT_VALUE) as u8
    }

    fn get_main_units(&self) -> i64 {
        self.formatted_money_value / CENTS_UPPER_LIMIT_VALUE
    }
}

impl Display for NFMoney {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (main_units, cents) = self.get_value();
        if cents < 10 {
            write!(f, "{}.0{}", main_units, cents)
        } else {
            write!(f, "{}.{}", main_units, cents)
        }
    }
}

impl Add for NFMoney {
    type Output = NFMoney;

    fn add(self, rhs: Self) -> Self::Output {
        NFMoney {
            formatted_money_value: self.formatted_money_value + rhs.formatted_money_value
        }
    }
}

impl Sub for NFMoney {
    type Output = NFMoney;

    fn sub(self, rhs: Self) -> Self::Output {
        NFMoney {
            formatted_money_value: self.formatted_money_value - rhs.formatted_money_value
        }
    }
}

impl PartialOrd for NFMoney {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.formatted_money_value.partial_cmp(&other.formatted_money_value)
    }
}

#[cfg(test)]
mod test {
    use crate::non_float_money::{NFMoney};

    #[test]
    fn test_correct_data_creation() {
        let value = NFMoney::new(10, 50);
        let stored_value = value.get_value();
        assert_eq!(stored_value, (10, 50))
    }

    #[test]
    fn test_sum_money_positives() {
        // Sum two positive ammounts that don't sum 100 cents
        let value1 = NFMoney::new(3, 15);
        let value2 = NFMoney::new(5, 7);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (8,22));

        // Sum two positive ammounts that sum 100 cents
        let value1 = NFMoney::new(3, 15);
        let value2 = NFMoney::new(5, 85);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (9,0));

        // Sum two positive ammounts that sum more than 100 cents
        let value1 = NFMoney::new(3, 55);
        let value2 = NFMoney::new(5, 70);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (9,25));
    }

    #[test]
    fn test_sum_money_negatives() {
        // Sum two negative ammounts that don't sum 100 cents
        let value1 = NFMoney::new(-3, 15);
        let value2 = NFMoney::new(-5, 7);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-8, 22));

        // Sum two negative ammounts that sum 100 cents
        let value1 = NFMoney::new(-3, 15);
        let value2 = NFMoney::new(-5, 85);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-9,0));

        // Sum two negative ammounts that sum more than 100 cents
        let value1 = NFMoney::new(-3, 55);
        let value2 = NFMoney::new(-5, 70);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-9,25));
    }

    #[test]
    fn test_sum_money_positive_and_negative_end_positive_main_units() {
        // Sum positive and negative ammounts with "positive" cents more than "negative" cents 
        let value1 = NFMoney::new(9, 50);
        let value2 = NFMoney::new(-3, 5);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (6, 45));

        // Sum positive and negative ammounts with cents that sum zero
        let value1 = NFMoney::new(10, 75);
        let value2 = NFMoney::new(-1, 75);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (9, 0));

        // Sum positive and negative ammounts with "positive" cents less than "negative" cents 
        let value1 = NFMoney::new(9, 40);
        let value2 = NFMoney::new(-3, 50);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (5, 90));
    }

    #[test]
    fn test_sum_money_positive_and_negative_end_zero_main_units() {
        // Sum positive and negative ammounts with "positive" cents more than "negative" cents 
        let value1 = NFMoney::new(10, 50);
        let value2 = NFMoney::new(-10, 5);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (0, 45));

        // Sum positive and negative ammounts that sum zero
        let value1 = NFMoney::new(10, 75);
        let value2 = NFMoney::new(-10, 75);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (0, 0));

        // Sum positive and negative ammounts with "positive" cents less than "negative" cents 
        let value1 = NFMoney::new(10, 40);
        let value2 = NFMoney::new(-10, 50);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (0, 10));
    }

    #[test]
    fn test_sum_money_positive_and_negative_end_negative_main_units() {
        // Sum positive and negative ammounts with "positive" cents more than "negative" cents 
        let value1 = NFMoney::new(1, 50);
        let value2 = NFMoney::new(-9, 5);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-7, 55));

        // Sum positive and negative ammounts with cents that sum zero
        let value1 = NFMoney::new(1, 75);
        let value2 = NFMoney::new(-10, 75);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-9, 0));

        // Sum positive and negative ammounts with "positive" cents less than "negative" cents 
        let value1 = NFMoney::new(3, 40);
        let value2 = NFMoney::new(-9, 50);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-6, 10));
    }

    #[test]
    fn test_sum_money_negative_and_positive_end_positive_main_units() {
        // Sum negative and positive ammounts with "negative" cents more than "positive" cents 
        let value1 = NFMoney::new(-3, 5);
        let value2 = NFMoney::new(9, 50);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (6, 45));

        // Sum negative and positive ammounts with cents that sum zero
        let value1 = NFMoney::new(-1, 75);
        let value2 = NFMoney::new(10, 75);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (9, 0));

        // Sum negative and positive ammounts with "negative" cents less than "positive" cents 
        let value1 = NFMoney::new(-3, 50);
        let value2 = NFMoney::new(9, 40);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (5, 90));
    }

    #[test]
    fn test_sum_money_negative_and_positive_end_zero_main_units() {
        // Sum negative and positive ammounts with "negative" cents more than "positive" cents 
        let value1 = NFMoney::new(-10, 5);
        let value2 = NFMoney::new(10, 50);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (0, 45));

        // Sum negative and positive ammounts that sum zero
        let value1 = NFMoney::new(-10, 75);
        let value2 = NFMoney::new(10, 75);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (0, 0));

        // Sum negative and positive ammounts with "negative" cents less than "positive" cents 
        let value1 = NFMoney::new(-10, 50);
        let value2 = NFMoney::new(10, 40);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (0, 10));
    }

    #[test]
    fn test_sum_money_negative_and_positive_end_negative_main_units() {
        // Sum negative and positive ammounts with "negative" cents more than "positive" cents 
        let value1 = NFMoney::new(-9, 5);
        let value2 = NFMoney::new(1, 50);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-7, 55));

        // Sum negative and positive ammounts with cents that sum zero
        let value1 = NFMoney::new(-10, 75);
        let value2 = NFMoney::new(1, 75);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-9, 0));

        // Sum negative and positive ammounts with "negative" cents less than "positive" cents 
        let value1 = NFMoney::new(-9, 50);
        let value2 = NFMoney::new(3, 40);
        let sum = value1 + value2;
        let stored_value = sum.get_value();
        assert_eq!(stored_value, (-6, 10));
    }
}