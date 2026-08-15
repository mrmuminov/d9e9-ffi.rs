use std::error::Error;
use std::fmt;

/// A semantic error reported by d9e9 or encountered while calling it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum D9e9Error {
    General,
    ShellBuiltinMisuse,
    CommandLineUsage,
    DataFormat,
    InputFileNotFound,
    PermissionDenied,
    Internal,
    Io,
    Temporary,
    Configuration,
    RequiredFieldMissing,
    TooManyArguments,
    TooFewArguments,
    ExternalIdentificationRequired,
    PublicKeyRequired,
    ClientVersionUnsupported,
    TokenNotFound,
    ConfigurationLoadFailed,
    InvalidEnvironmentVariable,
    StandardInputReadFailed,
    LogFileCreationFailed,
    InvalidMachineIdentifier,
    EmptyHardwareIdentifier,
    TokenFileNotFound,
    EmptyTokenFile,
    InvalidTokenFormat,
    InvalidTokenHash,
    InvalidDateFormat,
    SubscriptionExpired,
    TokenFileWriteFailed,
    KeyGenerationFailed,
    Base64DecodingFailed,
    KeyExchangeFailed,
    AesInitializationFailed { detail: Option<String> },
    IvGenerationFailed,
    InvalidChecksum,
    AesDecryptionFailed,
    HkdfDerivationFailed,
    DecryptionFailed,
    InputContainsNul,
    NullResponse,
    LibraryUnavailable { detail: String },
    MissingSymbol { detail: String },
    UnknownCode { code: i32, message: String },
}

impl D9e9Error {
    pub(crate) fn from_ffi(error: FfiError) -> Self {
        match error {
            FfiError::InBand { code, message } => Self::from_code(code, message),
            #[cfg(not(target_os = "ios"))]
            FfiError::LibraryNotFound(detail) => Self::LibraryUnavailable { detail },
            #[cfg(not(target_os = "ios"))]
            FfiError::SymbolNotFound(detail) => Self::MissingSymbol { detail },
            FfiError::InputContainsNul => Self::InputContainsNul,
            FfiError::NullResponse => Self::NullResponse,
        }
    }

    fn from_code(code: i32, message: String) -> Self {
        match code {
            1 => Self::General,
            2 => Self::ShellBuiltinMisuse,
            64 => Self::CommandLineUsage,
            65 => Self::DataFormat,
            66 => Self::InputFileNotFound,
            69 => Self::PermissionDenied,
            70 => Self::Internal,
            74 => Self::Io,
            75 => Self::Temporary,
            78 => Self::Configuration,
            100 => Self::RequiredFieldMissing,
            101 => Self::TooManyArguments,
            102 => Self::TooFewArguments,
            103 => Self::ExternalIdentificationRequired,
            104 => Self::PublicKeyRequired,
            105 => Self::ClientVersionUnsupported,
            106 => Self::TokenNotFound,
            130 => Self::ConfigurationLoadFailed,
            131 => Self::InvalidEnvironmentVariable,
            132 => Self::StandardInputReadFailed,
            133 => Self::LogFileCreationFailed,
            134 => Self::InvalidMachineIdentifier,
            135 => Self::EmptyHardwareIdentifier,
            136 => Self::TokenFileNotFound,
            137 => Self::EmptyTokenFile,
            138 => Self::InvalidTokenFormat,
            139 => Self::InvalidTokenHash,
            140 => Self::InvalidDateFormat,
            141 => Self::SubscriptionExpired,
            142 => Self::TokenFileWriteFailed,
            160 => Self::KeyGenerationFailed,
            161 if message.starts_with("Cannot decode base64 data") => Self::Base64DecodingFailed,
            161 if message.starts_with("Cannot generate shared keys") => Self::KeyExchangeFailed,
            162 => Self::AesInitializationFailed {
                detail: message
                    .strip_prefix("Failed to initialize AES cipher")
                    .and_then(|detail| detail.strip_prefix(": "))
                    .map(str::to_owned),
            },
            163 => Self::IvGenerationFailed,
            164 => Self::InvalidChecksum,
            165 => Self::AesDecryptionFailed,
            166 => Self::HkdfDerivationFailed,
            167 => Self::DecryptionFailed,
            _ => Self::UnknownCode { code, message },
        }
    }
}

impl fmt::Display for D9e9Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::General => f.write_str("general d9e9 error"),
            Self::ShellBuiltinMisuse => f.write_str("shell builtin misuse"),
            Self::CommandLineUsage => f.write_str("invalid command-line usage"),
            Self::DataFormat => f.write_str("invalid data format"),
            Self::InputFileNotFound => f.write_str("input file not found"),
            Self::PermissionDenied => f.write_str("permission denied"),
            Self::Internal => f.write_str("internal d9e9 error"),
            Self::Io => f.write_str("I/O error"),
            Self::Temporary => f.write_str("temporary failure"),
            Self::Configuration => f.write_str("configuration error"),
            Self::RequiredFieldMissing => f.write_str("a required field is missing"),
            Self::TooManyArguments => f.write_str("too many arguments"),
            Self::TooFewArguments => f.write_str("too few arguments"),
            Self::ExternalIdentificationRequired => {
                f.write_str("external identification is required")
            }
            Self::PublicKeyRequired => f.write_str("public key is required"),
            Self::ClientVersionUnsupported => f.write_str("client version is unsupported"),
            Self::TokenNotFound => f.write_str("token not found"),
            Self::ConfigurationLoadFailed => f.write_str("could not load configuration"),
            Self::InvalidEnvironmentVariable => f.write_str("invalid environment variable"),
            Self::StandardInputReadFailed => f.write_str("could not read standard input"),
            Self::LogFileCreationFailed => f.write_str("could not create log file"),
            Self::InvalidMachineIdentifier => f.write_str("invalid machine identifier"),
            Self::EmptyHardwareIdentifier => f.write_str("hardware identifier is empty"),
            Self::TokenFileNotFound => f.write_str("token file not found"),
            Self::EmptyTokenFile => f.write_str("token file is empty"),
            Self::InvalidTokenFormat => f.write_str("invalid token format"),
            Self::InvalidTokenHash => f.write_str("invalid token hash"),
            Self::InvalidDateFormat => f.write_str("invalid date format"),
            Self::SubscriptionExpired => f.write_str("subscription has expired"),
            Self::TokenFileWriteFailed => f.write_str("could not write token file"),
            Self::KeyGenerationFailed => f.write_str("could not generate keys"),
            Self::Base64DecodingFailed => f.write_str("could not decode base64 data"),
            Self::KeyExchangeFailed => f.write_str("could not exchange keys"),
            Self::AesInitializationFailed { detail: None } => {
                f.write_str("could not initialize AES cipher")
            }
            Self::AesInitializationFailed {
                detail: Some(detail),
            } => write!(f, "could not initialize AES cipher: {detail}"),
            Self::IvGenerationFailed => f.write_str("could not generate IV"),
            Self::InvalidChecksum => f.write_str("invalid checksum"),
            Self::AesDecryptionFailed => f.write_str("could not decrypt AES ciphertext"),
            Self::HkdfDerivationFailed => f.write_str("could not derive key using HKDF"),
            Self::DecryptionFailed => f.write_str("decryption failed"),
            Self::InputContainsNul => f.write_str("input contains a NUL byte"),
            Self::NullResponse => f.write_str("d9e9 returned a null response"),
            Self::LibraryUnavailable { detail } => write!(f, "d9e9 library unavailable: {detail}"),
            Self::MissingSymbol { detail } => write!(f, "d9e9 library symbol missing: {detail}"),
            Self::UnknownCode { code, message } => {
                write!(f, "unknown d9e9 error {code}: {message}")
            }
        }
    }
}

impl Error for D9e9Error {}

#[derive(Debug, Clone)]
pub(crate) enum FfiError {
    InBand {
        code: i32,
        message: String,
    },
    #[cfg(not(target_os = "ios"))]
    LibraryNotFound(String),
    #[cfg(not(target_os = "ios"))]
    SymbolNotFound(String),
    InputContainsNul,
    NullResponse,
}

impl fmt::Display for FfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InBand { code, message } => write!(f, "ERROR:{code}:{message}"),
            #[cfg(not(target_os = "ios"))]
            Self::LibraryNotFound(detail) => write!(f, "library not found: {detail}"),
            #[cfg(not(target_os = "ios"))]
            Self::SymbolNotFound(detail) => write!(f, "symbol not found: {detail}"),
            Self::InputContainsNul => f.write_str("input contains a NUL byte"),
            Self::NullResponse => f.write_str("d9e9 returned a null response"),
        }
    }
}
