# Version History

## 0.2.2

- Fixed the warnings from the latest `rust` and `clippy` version 1.100.1.

## 0.2.1

- Modified the way to use the log level, such as using the `log::info!()` instead of `info!()`.

## 0.2.0

- Added the dependency of `crc`.
- Removed the underscore in struct.
- Copied the `impl_bit_enum` from **ts_dynalene** to `enums.rs`.
- Copied the `FromBeByteSlice`, `impl_from_be_byte_slice`, `get_values_from_u8_array()`, `calculate_modbus_crc_and_update_frame()`, `verify_modbus_crc()`, and `get_index_from_array()` from **ts_dynalene** to `utility.rs`.
- Added the `tcp_client_server_common.rs` and `tcp_client.rs`.
- Updated the `tcp_server.rs`.

## 0.1.4

- Put the `TcpServer.read_string()` to be public.

## 0.1.3

- Used the `rubincr.lsst.org` for docker image in `Jenkinsfile`.

## 0.1.2

- Upgraded the dependencies.
- Added the macro rules: `impl_config_value_from_str` and `impl_config_value_for_int`.

## 0.1.1

- Improved the `Jenkinsfile`.

## 0.1.0

- Moved the functions and modules from **ts_mtm2_controller**.
