use chrono::Duration;
use serde::{Serialize, Deserialize};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use jsonwebtoken::errors::ErrorKind;
use sqlx::types::chrono::Utc;
use crate::error::{HttpError, ErrorMessage};

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenClaims{
    pub sub: String,
    pub iat: usize,
    pub exp: usize
}
pub fn create_token(
    user_id: &str,
    secret: &[u8],
    expires_in_seconds: i64
) -> Result<String, jsonwebtoken::errors::Error>{
    if user_id.is_empty(){
        return Err(ErrorKind::InvalidSubject.into());
    }
    let now = Utc::now();
    let iat = now.timestamp() as usize;
    let exp = (now + Duration::minutes(expires_in_seconds)).timestamp() as usize;
    let claim = TokenClaims{
        sub: user_id.to_string(),
        iat,
        exp
    };
    encode(
        &Header::default(),
        &claim,
        &EncodingKey::from_secret(secret),
    )
}

pub fn decode_token<T: Into<String>>(
    token: T,
    secret: &[u8]
) -> Result<String, HttpError>{
    let decode = decode::<TokenClaims>(
        &token.into(),
        &DecodingKey::from_secret(secret),
        &Validation::new(jsonwebtoken::Algorithm::HS256)
    );
    match decode{
        Ok(token) => Ok(token.claims.sub),
        Err(_) => Err(HttpError::unauthorized(ErrorMessage::InvalidToken.to_string()))
    }
}