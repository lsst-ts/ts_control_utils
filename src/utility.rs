// This file is part of ts_control_utils.
//
// Developed for the Vera Rubin Observatory Systems.
// This product includes software developed by the LSST Project
// (https://www.lsst.org).
// See the COPYRIGHT file at the top-level directory of this distribution
// for details of code ownership.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use approx::assert_relative_eq;
use config::Config;
use crc::Crc;
use serde_json::Value;
use std::fmt::Display;
use std::io::{Read, Write};
use std::mem::size_of;
use std::net::TcpStream;
use std::path::Path;
use std::str::FromStr;
use std::thread::sleep;
use std::time::Duration;

/// Trait for numeric types that can be parsed from a big-endian byte slice.
pub trait FromBeByteSlice: Copy + Default {
    /// Number of bytes needed to represent a single value.
    const SIZE: usize;

    /// Parse a single value from a big-endian byte slice of length `SIZE`.
    fn from_be_byte_slice(bytes: &[u8]) -> Self;
}

/// Implement `FromBeByteSlice` for one or more numeric types that provide an
/// inherent `from_be_bytes()` constructor (e.g. `u16`, `i32`, `f64`).
macro_rules! impl_from_be_byte_slice {
    ($($type:ty),+ $(,)?) => {
        $(
            impl FromBeByteSlice for $type {
                const SIZE: usize = size_of::<$type>();

                fn from_be_byte_slice(bytes: &[u8]) -> Self {
                    <$type>::from_be_bytes(bytes.try_into().unwrap())
                }
            }
        )+
    };
}

impl_from_be_byte_slice!(u16, u32, u64, i16, i32, i64, f32, f64);

/// Get the `T` values from a byte array. The byte array is expected to
/// contain `N` consecutive big-endian values of `T`.
///
/// # Arguments
/// * `frame` - The byte array containing the values.
///
/// # Returns
/// An array of `N` values of `T` extracted from the byte array. Returns
/// `None` if the length of the byte array does not match the expected
/// length of `N * size_of::<T>()` bytes.
pub fn get_values_from_u8_array<T: FromBeByteSlice, const N: usize>(
    frame: &[u8],
) -> Option<[T; N]> {
    if frame.len() != N * T::SIZE {
        return None;
    }

    let mut values = [T::default(); N];
    for (index, value) in values.iter_mut().enumerate() {
        *value = T::from_be_byte_slice(&frame[index * T::SIZE..(index + 1) * T::SIZE]);
    }

    Some(values)
}

/// Implement `ConfigValue` for the types that can be parsed from a string.
///
/// # Parameters
/// * `$t` - Types to implement `ConfigValue` for.
macro_rules! impl_config_value_from_str {
    ($($t:ty),+ $(,)?) => {
        $(
            impl ConfigValue for $t {
                fn parse_value(s: &str) -> Self {
                    parse_value_from_str::<$t>(s, stringify!($t))
                }
            }
        )+
    };
}

/// Implement `ConfigValue` for integer types that support prefixed radix
/// strings.
///
/// Supported prefixes are `0x`/`0X` (hex), `0b`/`0B` (binary), and `0o`/`0O`
/// (octal). Prefixed values may include an optional sign.
///
/// # Parameters
/// * `$t` - Integer types to implement `ConfigValue` for.
macro_rules! impl_config_value_from_int {
    ($($t:ty),+ $(,)?) => {
        $(
            impl ConfigValue for $t {
                fn parse_value(s: &str) -> Self {
                    let (sign, magnitude) = if let Some(rest) = s.strip_prefix('-') {
                        ("-", rest)
                    } else if let Some(rest) = s.strip_prefix('+') {
                        ("+", rest)
                    } else {
                        ("", s)
                    };

                    let prefixed = magnitude
                        .strip_prefix("0x")
                        .or_else(|| magnitude.strip_prefix("0X"))
                        .map(|digits| (16, digits))
                        .or_else(|| {
                            magnitude
                                .strip_prefix("0b")
                                .or_else(|| magnitude.strip_prefix("0B"))
                                .map(|digits| (2, digits))
                        })
                        .or_else(|| {
                            magnitude
                                .strip_prefix("0o")
                                .or_else(|| magnitude.strip_prefix("0O"))
                                .map(|digits| (8, digits))
                        });

                    if let Some((radix, digits)) = prefixed {
                        let literal = if sign.is_empty() {
                            digits.to_string()
                        } else {
                            format!("{sign}{digits}")
                        };

                        <$t>::from_str_radix(&literal, radix).unwrap_or_else(|err| {
                            panic!("{s} should parse as {}: {err}", stringify!($t))
                        })
                    } else {
                        parse_value_from_str::<$t>(s, stringify!($t))
                    }
                }
            }
        )+
    };
}

/// Trait for parsing the configuration value.
///
/// # Parameters
/// * `Self` - Type of the configuration value.
pub trait ConfigValue: Sized {
    /// Parse the configuration value.
    ///
    /// # Parameters
    /// * `s` - String to parse.
    ///
    /// # Returns
    /// The parsed configuration value.
    fn parse_value(s: &str) -> Self;
}

/// Parse the configuration value from the string.
///
/// # Parameters
/// * `s` - String to parse.
/// * `type_name` - Name of the type to parse.
///
/// # Returns
/// The parsed configuration value.
fn parse_value_from_str<T>(s: &str, type_name: &str) -> T
where
    T: FromStr,
    T::Err: Display,
{
    s.parse::<T>()
        .unwrap_or_else(|err| panic!("{s} should parse as {type_name}: {err}"))
}

impl_config_value_from_str!(f32, f64, bool, String);
impl_config_value_from_int!(usize, i8, u8, i16, u16, i32, u32, i64, u64);

/// Get the configuation from the file.
///
/// # Parameters
/// * `filepath` - Path to the config file.
///
/// # Returns
/// The configuration.
pub fn get_config(filepath: &Path) -> Config {
    let name = filepath
        .to_str()
        .unwrap_or_else(|| panic!("Should have the file name in the {:?}", filepath));

    Config::builder()
        .add_source(config::File::with_name(name))
        .build()
        .unwrap_or_else(|_| panic!("Should be able to read the {name}"))
}

/// Get the parameter from the file.
///
/// # Parameters
/// * `filepath` - Path to the config file.
/// * `key` - Key to find the parameter in the config file.
///
/// # Returns
/// The parameter.
pub fn get_parameter<T: ConfigValue>(filepath: &Path, key: &str) -> T {
    let config = get_config(filepath);

    config
        .get_string(key)
        .map(|v| T::parse_value(&v))
        .unwrap_or_else(|_| panic!("Should find the {key} in the {:?}", filepath))
}

/// Get the array parameter from the file.
///
/// # Parameters
/// * `filepath` - Path to the config file.
/// * `key` - Key to find the parameter in the config file.
///
/// # Returns
/// The array parameter.
pub fn get_parameter_array<T: ConfigValue>(filepath: &Path, key: &str) -> Vec<T> {
    let config = get_config(filepath);
    let config_array = config
        .get_array(key)
        .unwrap_or_else(|_| panic!("Should find the {key} in the {:?}", filepath));

    config_array
        .iter()
        .map(|x| T::parse_value(&x.clone().into_string().expect("Should be a string")))
        .collect()
}

/// Get the matrix parameter from the file.
///
/// # Parameters
/// * `filepath` - Path to the config file.
/// * `key` - Key to find the parameter in the config file.
///
/// # Returns
/// The matrix parameter.
pub fn get_parameter_matrix<T: ConfigValue>(filepath: &Path, key: &str) -> Vec<Vec<T>> {
    let config = get_config(filepath);
    let config_array = config
        .get_array(key)
        .unwrap_or_else(|_| panic!("Should find the {key} in the {:?}", filepath));

    config_array
        .iter()
        .map(|x| {
            x.clone()
                .into_array()
                .unwrap()
                .iter()
                .map(|y| T::parse_value(&y.clone().into_string().unwrap()))
                .collect()
        })
        .collect()
}

/// Calculate the Modbus cyclic redundancy check (CRC) checksum for the given
/// frame and update it.
///
/// # Arguments
/// * `crc` - The CRC calculator to compute the checksum.
/// * `frame` - The frame to be updated with the CRC checksum (final two
///   bytes).
///
/// # Panics
/// Panics if the frame length is less than 3 bytes, as at least 1 byte of
/// data and 2 bytes for CRC are required.
pub fn calculate_modbus_crc_and_update_frame(crc: &Crc<u16>, frame: &mut [u8]) {
    let length = frame.len();
    if length < 3 {
        panic!("Modbus frame must have at least 3 bytes to accommodate data and CRC.");
    }

    let checksum = crc.checksum(&frame[..length - 2]);

    // Convert to Little-Endian (Low byte first)
    let crc_bytes = checksum.to_le_bytes();

    frame[length - 2] = crc_bytes[0];
    frame[length - 1] = crc_bytes[1];
}

/// Verify the Modbus cyclic redundancy check (CRC) of a received frame.
///
/// # Arguments
/// * `frame` - The received frame to be verified.
///
/// # Returns
/// `true` if the CRC is valid, `false` otherwise.
pub fn verify_modbus_crc(crc: &Crc<u16>, frame: &[u8]) -> bool {
    // Not enough data for CRC-16 (2 bytes) + at least 1 byte of data
    let frame_length = frame.len();
    if frame_length < 3 {
        return false;
    }

    let data = &frame[..frame_length - 2];
    let crc_received = u16::from_le_bytes([frame[frame_length - 2], frame[frame_length - 1]]);
    let crc_calculated = crc.checksum(data);

    crc_received == crc_calculated
}

/// Get the index of a value in an array.
///
/// # Arguments
/// * `array` - The array to search.
/// * `value` - The value to find.
///
/// # Returns
/// The index of the value if found, `None` otherwise.
pub fn get_index_from_array<T: PartialEq>(array: &[T], value: &T) -> Option<usize> {
    array.iter().position(|x| *x == *value)
}

/// Assert that two vectors are equal within a relative tolerance.
///
/// # Parameters
/// * `v1` - First vector.
/// * `v2` - Second vector.
/// * `epsilon` - Relative tolerance.
///
/// # Panics
/// If the two vectors are not equal within the relative tolerance.
pub fn assert_relative_eq_vector(v1: &[f64], v2: &[f64], epsilon: f64) {
    assert_eq!(v1.len(), v2.len());
    for (a, b) in v1.iter().zip(v2.iter()) {
        assert_relative_eq!(a, b, epsilon = epsilon);
    }
}

/// TCP/IP client writes the message and sleep.
///
/// # Arguments
/// * `client` - TCP/IP client.
/// * `message` - Message to write.
/// * `sleep_time` - Sleep time in milliseconds.
///
/// # Panics
/// If the TCP stream of the client cannot write or flush.
pub fn client_write_and_sleep(client: &mut TcpStream, message: &str, sleep_time: u64) {
    client
        .write_all(message.as_bytes())
        .expect("Tcp stream should write.");
    client.flush().expect("Tcp stream should flush.");

    sleep(Duration::from_millis(sleep_time));
}

/// TCP/IP client reads the message and assert.
///
/// # Arguments
/// * `client` - TCP/IP client.
/// * `expected` - Expected message.
///
/// # Panics
/// If the TCP stream of the client cannot read.
pub fn client_read_and_assert(client: &mut TcpStream, expected: &str) {
    let mut buffer = vec![0; expected.len()];
    match client.read(&mut buffer) {
        Ok(_) => assert_eq!(std::str::from_utf8(&buffer).unwrap(), expected),
        Err(error) => panic!("{error}"),
    }
}

/// TCP/IP client reads the JSON message.
///
/// # Arguments
/// * `client` - TCP/IP client.
/// * `terminator` - Terminator of the message.
///
/// # Returns
/// JSON message.
pub fn client_read_json(client: &mut TcpStream, terminator: &[u8]) -> Value {
    let mut buffer = Vec::new();
    loop {
        let mut byte = [0; 1];
        client
            .read_exact(&mut byte)
            .expect("Tcp stream of the client should read.");

        buffer.push(byte[0]);
        if buffer.ends_with(terminator) {
            break;
        }
    }

    serde_json::from_slice(&buffer[0..(buffer.len() - terminator.len())])
        .expect("Should be able to convert to JSON.")
}

#[cfg(test)]
mod tests {
    use super::*;

    use approx::assert_relative_eq;
    use crc::CRC_16_MODBUS;
    use std::f64::EPSILON;
    use tempfile::Builder;

    #[test]
    fn test_get_values_from_u8_array_u16() {
        let frame: [u8; 4] = [0x12, 0x34, 0xAB, 0xCD];
        assert_eq!(
            get_values_from_u8_array::<u16, 2>(&frame),
            Some([0x1234, 0xABCD])
        );
    }

    #[test]
    fn test_get_values_from_u8_array_i32() {
        let frame: [u8; 8] = [0x00, 0x00, 0x00, 0x01, 0xFF, 0xFF, 0xFF, 0xFF];
        assert_eq!(get_values_from_u8_array::<i32, 2>(&frame), Some([1, -1]));
    }

    #[test]
    fn test_get_values_from_u8_array_f32() {
        let frame: [u8; 8] = [0x3f, 0x80, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00];
        assert_eq!(get_values_from_u8_array::<f32, 2>(&frame), Some([1.0, 2.0]));
    }

    #[test]
    fn test_get_values_from_u8_array_f64() {
        let frame: [u8; 8] = [0xbf, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(get_values_from_u8_array::<f64, 1>(&frame), Some([-1.0]));
    }

    #[test]
    fn test_get_config() {
        let mut file = Builder::new().suffix(".yaml").tempfile().unwrap();
        let _ = writeln!(file, "setting: 0.94");

        let setting = get_config(file.path()).get_float("setting").unwrap();

        assert_relative_eq!(setting, 0.94, epsilon = EPSILON);
    }

    #[test]
    fn test_get_parameter() {
        let mut file = Builder::new().suffix(".yaml").tempfile().unwrap();
        let content = r#"
            setting_str: 'abc'
            setting_float: 0.94
            setting_bool: true
            setting_i8_bin: -0b01
            setting_u8_bin: 0B011
            setting_i8_oct: -0o177
            setting_u8_oct: 0O377
            setting_i8_dec: -3
            setting_u8_dec: 5
            setting_i8_hex: -0x7f
            setting_u8_hex: 0Xfe
            setting_i16_hex: -0x1234
            setting_u16_hex: 0Xabcd
            setting_i32_hex: -0x123456
            setting_u32_hex: 0X89abcdef
            setting_i64_hex: -0x123456789abcdef
            setting_u64_hex: 0Xff800003fffffff8
        "#;
        let _ = writeln!(file, "{}", content);

        let filepath = file.path();

        let setting_str: String = get_parameter(filepath, "setting_str");
        assert_eq!(setting_str, "abc");

        let setting_float: f64 = get_parameter(filepath, "setting_float");
        assert_relative_eq!(setting_float, 0.94, epsilon = EPSILON);

        let setting_bool: bool = get_parameter(filepath, "setting_bool");
        assert!(setting_bool);

        let setting_i8_bin: i8 = get_parameter(filepath, "setting_i8_bin");
        assert_eq!(setting_i8_bin, -0b01_i8);

        let setting_u8_bin: u8 = get_parameter(filepath, "setting_u8_bin");
        assert_eq!(setting_u8_bin, 0b011_u8);

        let setting_i8_oct: i8 = get_parameter(filepath, "setting_i8_oct");
        assert_eq!(setting_i8_oct, -0o177_i8);

        let setting_u8_oct: u8 = get_parameter(filepath, "setting_u8_oct");
        assert_eq!(setting_u8_oct, 0o377_u8);

        let setting_i8_dec: i8 = get_parameter(filepath, "setting_i8_dec");
        assert_eq!(setting_i8_dec, -3_i8);

        let setting_u8_dec: u8 = get_parameter(filepath, "setting_u8_dec");
        assert_eq!(setting_u8_dec, 5_u8);

        let setting_i8_hex: i8 = get_parameter(filepath, "setting_i8_hex");
        assert_eq!(setting_i8_hex, -0x7f_i8);

        let setting_u8_hex: u8 = get_parameter(filepath, "setting_u8_hex");
        assert_eq!(setting_u8_hex, 0xfe_u8);

        let setting_i16_hex: i16 = get_parameter(filepath, "setting_i16_hex");
        assert_eq!(setting_i16_hex, -0x1234_i16);

        let setting_u16_hex: u16 = get_parameter(filepath, "setting_u16_hex");
        assert_eq!(setting_u16_hex, 0xabcd_u16);

        let setting_i32_hex: i32 = get_parameter(filepath, "setting_i32_hex");
        assert_eq!(setting_i32_hex, -0x123456_i32);

        let setting_u32_hex: u32 = get_parameter(filepath, "setting_u32_hex");
        assert_eq!(setting_u32_hex, 0x89ab_cdef_u32);

        let setting_i64_hex: i64 = get_parameter(filepath, "setting_i64_hex");
        assert_eq!(setting_i64_hex, -0x123456789abcdef_i64);

        let setting_u64_hex: u64 = get_parameter(filepath, "setting_u64_hex");
        assert_eq!(setting_u64_hex, 0xff800003fffffff8_u64);
    }

    #[test]
    #[should_panic(expected = "Should be able to read the wrong.yaml")]
    fn test_get_config_panic() {
        get_config(Path::new("wrong.yaml"));
    }

    #[test]
    fn test_get_parameter_array() {
        let mut file = Builder::new().suffix(".yaml").tempfile().unwrap();
        let _ = writeln!(file, "setting_array: [1.0, 2.0]");

        let setting_array: Vec<usize> = get_parameter_array(file.path(), "setting_array");

        assert_eq!(setting_array.len(), 2);
    }

    #[test]
    fn test_get_parameter_matrix() {
        let mut file = Builder::new().suffix(".yaml").tempfile().unwrap();
        let _ = writeln!(file, "setting_matrix: [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]");

        let setting_matrix: Vec<Vec<f64>> = get_parameter_matrix(file.path(), "setting_matrix");

        assert_eq!(setting_matrix, vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    }

    #[test]
    fn test_calculate_modbus_crc_and_update_frame() {
        let crc = Crc::<u16>::new(&CRC_16_MODBUS);

        let mut frame_1 = [1, 2, 3, 4, 0, 0];
        calculate_modbus_crc_and_update_frame(&crc, &mut frame_1);

        assert_eq!(frame_1, [1, 2, 3, 4, 0xA1, 0x2B]);

        let mut frame_2 = [1, 2, 3, 4, 0, 0, 0];
        calculate_modbus_crc_and_update_frame(&crc, &mut frame_2);

        assert_eq!(frame_2, [1, 2, 3, 4, 0, 0xEA, 0xB8]);

        let mut frame_3 = [0x01, 0x03, 0x0, 0x04, 0x0, 0x02, 0x0, 0x0];
        calculate_modbus_crc_and_update_frame(&crc, &mut frame_3);

        assert_eq!(frame_3, [0x01, 0x03, 0x0, 0x04, 0x0, 0x02, 0x85, 0xCA]);
    }

    #[should_panic(
        expected = "Modbus frame must have at least 3 bytes to accommodate data and CRC."
    )]
    #[test]
    fn test_calculate_modbus_crc_and_update_frame_panic() {
        let crc = Crc::<u16>::new(&CRC_16_MODBUS);

        calculate_modbus_crc_and_update_frame(&crc, &mut [0; 2]);
    }

    #[test]
    fn test_verify_modbus_crc() {
        let crc = Crc::<u16>::new(&CRC_16_MODBUS);

        // Valid frame with correct CRC
        let frame_valid: [u8; 8] = [0x01, 0x03, 0x0, 0x04, 0x0, 0x02, 0x85, 0xCA];

        assert!(verify_modbus_crc(&crc, &frame_valid));

        // Invalid frame with corrupted value
        let frame_invalid: [u8; 8] = [0x00, 0x03, 0x0, 0x04, 0x0, 0x02, 0x85, 0xCA];

        assert!(!verify_modbus_crc(&crc, &frame_invalid));

        // No enough data
        let frame_short: [u8; 2] = [0x01, 0x03];
        assert!(!verify_modbus_crc(&crc, &frame_short));
    }

    #[test]
    fn test_get_index_from_array() {
        let array = [10, 20, 30, 40, 50];

        assert_eq!(get_index_from_array(&array, &30), Some(2));
        assert_eq!(get_index_from_array(&array, &60), None);
    }

    #[test]
    fn test_assert_relative_eq_vector() {
        assert_relative_eq_vector(&vec![1.0, 2.0, 3.0], &vec![1.0, 2.0, 3.0], EPSILON);
    }

    #[test]
    #[should_panic(expected = "`left == right` failed")]
    fn test_assert_relative_eq_vector_panic_1() {
        assert_relative_eq_vector(&vec![0.0, 0.0], &vec![0.0, 1.0, 0.0], EPSILON);
    }

    #[test]
    #[should_panic(
        expected = "assert_relative_eq!(a, b, epsilon = epsilon)\n\n    left  = 0.1\n    right = 1.1\n\n"
    )]
    fn test_assert_relative_eq_vector_panic_2() {
        assert_relative_eq_vector(&vec![0.0, 0.1, 0.0], &vec![0.0, 1.1, 0.0], EPSILON);
    }
}
