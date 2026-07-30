use core::str;
use std::io::{self, Error};

const EXPECTED_INPUT_LEN: usize = 16;
fn main() {
    let mut buffer = String::new();
    println!("Enter card number:");

    io::stdin()
        .read_line(&mut buffer)
        .expect("Failed to read a line");
    let card_num = buffer.trim();
    let digits_array = transform_to_a_card_number_arr(card_num).unwrap();
    let is_valid = check_against_luhn_algo(&digits_array);
    if is_valid {
        println!("Card is valid")
    } else {
        println!("Card is not valid")
    }
}

fn transform_to_a_card_number_arr(str: &str) -> Result<[u8; 16], Error> {
    if str.len() != EXPECTED_INPUT_LEN {
        return Err(Error::new(
            io::ErrorKind::InvalidInput,
            "String length is not 16 chars",
        ));
    }

    if !str.chars().all(|c| c.is_ascii_digit()) {
        return Err(Error::new(
            io::ErrorKind::InvalidInput,
            "Not all chars are asci nums",
        ));
    }

    let mut digits_array: [u8; 16] = [0; 16];
    for (index, char) in str.chars().enumerate() {
        digits_array[index] = char.to_digit(10).unwrap() as u8;
    }
    Ok(digits_array)
}

fn check_against_luhn_algo(nums: &[u8]) -> bool {
    if nums.is_empty() {
        return false;
    }
    let mut array_index = nums.len() - 1; //15
    let mut check_sum: usize = 0;
    loop {
        let mut num = nums[array_index];
        if array_index % 2 == 0 {
            num = num << 1;
            if num > 9 {
                num = num - 9;
            }
            check_sum += num as usize;
        } else {
            check_sum += num as usize;
        }
        if array_index == 0 {
            break;
        }
        array_index -= 1;
    }

    println!("{check_sum:?}");

    if check_sum % 10 == 0 { true } else { false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_16_digit_card_number() {
        let nums = [4, 5, 3, 9, 1, 4, 8, 8, 0, 3, 4, 3, 6, 4, 6, 7];

        assert!(check_against_luhn_algo(&nums));
    }

    #[test]
    fn invalid_16_digit_card_number() {
        let nums = [4, 5, 3, 9, 1, 4, 8, 8, 0, 3, 4, 3, 6, 4, 6, 8];

        assert!(!check_against_luhn_algo(&nums));
    }

    #[test]
    fn valid_short_number() {
        let nums = [7, 9, 9, 2, 7, 3, 9, 8, 7, 1, 0, 1, 3];

        assert!(check_against_luhn_algo(&nums));
    }

    #[test]
    fn invalid_short_number() {
        let nums = [7, 9, 9, 2, 7, 3, 9, 8, 7, 1, 4];

        assert!(!check_against_luhn_algo(&nums));
    }

    #[test]
    fn empty_slice_is_invalid() {
        let nums: [u8; 0] = [];

        assert!(!check_against_luhn_algo(&nums));
    }
}
