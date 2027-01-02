use crate::shared::api_error::ApiError;
use qrcodegen::{QrCode, QrCodeEcc};
use serde::Serialize;
use std::fmt::Write;
use totp_rs::{Builder, Totp};

const SECRET_BYTES: usize = 20;
const ISSUER: &str = "Codename RUN admin";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticatorSetup {
    secret: String,
    link: String,
    qr_size: i32,
    qr_path: String,
}

pub fn new_secret() -> Result<Vec<u8>, ApiError> {
    let mut secret = vec![0; SECRET_BYTES];
    getrandom::fill(&mut secret).map_err(ApiError::unavailable)?;
    Ok(secret)
}

pub fn setup(name: &str, secret: Vec<u8>) -> Result<AuthenticatorSetup, ApiError> {
    let codes = codes(name, secret)?;
    let link = codes.to_url().map_err(ApiError::unavailable)?;
    let qr = QrCode::encode_text(&link, QrCodeEcc::Medium).map_err(ApiError::unavailable)?;
    Ok(AuthenticatorSetup {
        secret: codes.secret().to_base32(),
        link,
        qr_size: qr.size(),
        qr_path: svg_path(&qr),
    })
}

pub fn matching_step(name: &str, secret: Vec<u8>, code: &str) -> Result<Option<i64>, ApiError> {
    let code: String = code.split_whitespace().collect();
    codes(name, secret)?
        .check_current(&code)
        .map(i64::try_from)
        .transpose()
        .map_err(ApiError::unavailable)
}

fn codes(name: &str, secret: Vec<u8>) -> Result<Totp, ApiError> {
    Builder::new()
        .with_secret(secret)
        .with_account_name(name)
        .with_issuer(Some(ISSUER))
        .build()
        .map_err(ApiError::unavailable)
}

fn svg_path(qr: &QrCode) -> String {
    let mut path = String::new();
    for y in 0..qr.size() {
        for x in (0..qr.size()).filter(|x| qr.get_module(*x, y)) {
            let _ = write!(path, "M{x} {y}h1v1h-1z");
        }
    }
    path
}
