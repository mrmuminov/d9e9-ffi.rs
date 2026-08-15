# d9e9

Safe Rust bindings for the [d9e9 FFI](https://git.dataprizma.uz/d9e9/d9e9-ffi) Go
c-shared library: X25519 key generation, AES encryption and decryption.

## How it loads the library

The prebuilt library is **not** built from Go source by this crate. It is found
at runtime:

- **Linux / Android:** `dlopen` (via `libloading`), searched in this order:
    1. `$D9E9_LIB_DIR` (`libd9e9.so` or the target's `make` output)
    2. the d9e9-ffi checkout's `build/` directory
    3. next to the executable
    4. the loader default: `LD_LIBRARY_PATH`, system directories
       (`/usr/lib`, ...), and on Android the app's native library directory
       (`lib/<abi>/` inside the APK)
- **iOS:** the Go **c-archive** (`build/ios/d9e9_device_arm64.a` /
  `d9e9_sim_arm64.a`, produced by `make ios` on macOS) is linked statically by
  `build.rs`. Device and simulator archives are picked automatically from the
  `TARGET` (search: `$D9E9_LIB_DIR`, then the repo's `build/ios/` directory).

The crate does not link a `.so` at compile time. If no runtime library can be
loaded, calls return `Err(D9e9Error::LibraryUnavailable { .. })`.

## Usage

```rust
use d9e9::{decode, encode, generate};

let host_name = String::from("host-name");
let ext_id = String::from("ext-id");
let public_key = generate(&host_name, &ext_id)?; // base64
let ciphertext = encode(&host_name, &ext_id, &public_key, "secret")?; // base64
let plaintext = decode(&host_name, &ext_id, &public_key, &ciphertext)?;
```

Every input accepts `impl AsRef<str>`, so callers can pass borrowed `&str`,
`&String`, `String`, or `Cow<str>` values. The temporary NUL-terminated C
buffer is owned only inside the call.

## Producing the library

```sh
# Linux:
make build # produces build/d9e9_linux_amd64.so; the checkout loader finds it

# Android: package build/d9e9_android_arm64-v8a.so (or armeabi-v7a) into the
# APK as lib/<abi>/libd9e9.so

# iOS (on macOS):
make ios                       # produces build/ios/*.a
```

## Errors

`D9e9Error` is the only public error type. The private C ABI layer parses the
Go `ERROR:<code>:<message>` transport string and maps known error codes to
named variants:

| Go code | `D9e9Error` variant |
|---------|----------------------|
| `103` | `ExternalIdentificationRequired` |
| `104` | `PublicKeyRequired` |
| `160` | `KeyGenerationFailed` |
| `161` | `Base64DecodingFailed` or `KeyExchangeFailed` |
| `162` | `AesInitializationFailed { detail }` |
| `163`–`167` | `IvGenerationFailed` through `DecryptionFailed` |

All remaining defined Go codes are likewise represented by a named variant.
Unknown or future codes become `D9e9Error::UnknownCode { code, message }`.
Other public variants cover `InputContainsNul`, `NullResponse`,
`LibraryUnavailable { detail }`, and `MissingSymbol { detail }`.

### Known limitation

The Go side reports errors in-band as `ERROR:<code>:<message>`. Decrypted
plaintext that literally starts with that prefix is therefore reported as an
error (the corresponding `D9e9Error` variant). The protocol is shared with
other consumers (PHP, Kotlin) and is kept frozen.

## Notes

- Linux is runtime-tested; Android and iOS paths are compile-checked but need
  to be exercised on real targets.
- Calls are thread-safe (no shared state on the Rust side; the Go c-shared
  library supports concurrent calls).
- The Go runtime is embedded in the library: it installs its own signal
  handlers and, if a Go panic is not recovered, aborts the whole process. Do
  not `fork()` a process after the first call.
- Memory returned by the library is freed automatically (`FreeMemory`).
