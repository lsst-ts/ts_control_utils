# Version History

## 0.2.0

- Add the dependency of `crc`.
- Remove the underscore in struct.
- Copy the `impl_bit_enum` from **ts_dynalene** to `enums.rs`.
- Copy the `FromBeByteSlice`, `impl_from_be_byte_slice`, `get_values_from_u8_array()`, `calculate_modbus_crc_and_update_frame()`, `verify_modbus_crc()`, and `get_index_from_array()` from **ts_dynalene** to `utility.rs`.
- Add the `tcp_client_server_common.rs` and `tcp_client.rs`.
- Update the `tcp_server.rs`.

## 0.1.4

- Put the `TcpServer.read_string()` to be public.

## 0.1.3

- Use the `rubincr.lsst.org` for docker image in `Jenkinsfile`.

## 0.1.2

- Upgrade the dependencies.
- Add the macro rules: `impl_config_value_from_str` and `impl_config_value_for_int`.

## 0.1.1

- Improve the `Jenkinsfile`.

## 0.1.0

- Move the functions and modules from **ts_mtm2_controller**.
