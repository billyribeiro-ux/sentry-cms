use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::config::AuthConfig;
use crate::error::{AppError, Result};

pub mod middleware;
pub mod scopes;

pub use middleware::{auth_middleware, AuthUser};
pub use scopes::Scope;

/// Hash a password using Argon2id
pub fn hash_password(password: &str, config: &AuthConfig) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon2::Params::new(
            config.argon2_memory_cost,
            config.argon2_time_cost,
            config.argon2_parallelism,
            None,
        )
        .map_err(|_| AppError::PasswordHash)?,
    );

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|_| AppError::PasswordHash)?
        .to_string();

    Ok(password_hash)
}

/// Verify a password against a hash
pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    let parsed_hash = PasswordHash::new(hash).map_err(|_| AppError::PasswordHash)?;

    let argon2 = Argon2::default();
    let is_valid = argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok();

    Ok(is_valid)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,       // User ID
    pub exp: i64,       // Expiration timestamp
    pub iat: i64,       // Issued at timestamp
    pub scopes: Vec<String>,
    pub is_superuser: bool,
}

/// Generate a JWT token for a user
pub fn generate_token(
    user_id: i64,
    scopes: Vec<String>,
    is_superuser: bool,
    config: &AuthConfig,
) -> Result<String> {
    let now = chrono::Utc::now().timestamp();
    let exp = now + (config.jwt_expiry_hours * 3600);

    let claims = Claims {
        sub: user_id,
        exp,
        iat: now,
        scopes,
        is_superuser,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Jwt(e.to_string()))?;

    Ok(token)
}

/// Validate a JWT token
pub fn validate_token(token: &str, config: &AuthConfig) -> Result<Claims> {
    let validation = Validation::default();

    let decoded = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|e| AppError::Jwt(e.to_string()))?;

    // Check expiration manually for better error handling
    let now = chrono::Utc::now().timestamp();
    if decoded.claims.exp < now {
        return Err(AppError::Jwt("Token expired".to_string()));
    }

    Ok(decoded.claims)
}

/// Generate a random API token
pub fn generate_api_token() -> String {
    use rand::Rng;
    const TOKEN_LENGTH: usize = 32;
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

    let mut rng = rand::thread_rng();
    let token: String = (0..TOKEN_LENGTH)
        .map(|_| {
            let idx = rng.gen_range(0..ALPHABET.len());
            ALPHABET[idx] as char
        })
        .collect();

    format!("sntry_{}", token)
}

/// Hash an API token for storage
pub fn hash_token(token: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    format!("{:x}", hasher.finalize())
}
