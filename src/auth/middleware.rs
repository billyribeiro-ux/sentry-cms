use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use std::sync::Arc;

use crate::{
    auth::{validate_token, Claims},
    config::Config,
    error::{AppError, Result},
    AppState,
};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i64,
    pub scopes: Vec<String>,
    pub is_superuser: bool,
}

impl AuthUser {
    pub fn has_scope(&self, scope: &str) -> bool {
        self.is_superuser || self.scopes.contains(&scope.to_string())
    }
}

/// Extract auth token from request and validate it
pub async fn auth_middleware(
    State(state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Result<Response> {
    // Extract Authorization header
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());

    let auth_user = match auth_header {
        Some(header) if header.starts_with("Bearer ") => {
            let token = &header[7..];
            let claims = validate_token(token, &state.config.auth)?;
            AuthUser {
                user_id: claims.sub,
                scopes: claims.scopes,
                is_superuser: claims.is_superuser,
            }
        }
        _ => {
            return Err(AppError::Unauthorized);
        }
    };

    // Add user to request extensions
    request.extensions_mut().insert(auth_user);

    Ok(next.run(request).await)
}

/// Optional auth - doesn't fail if no token present
pub async fn optional_auth_middleware(
    State(state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());

    let auth_user = auth_header
        .and_then(|header| {
            if header.starts_with("Bearer ") {
                let token = &header[7..];
                validate_token(token, &state.config.auth).ok().map(|claims| AuthUser {
                    user_id: claims.sub,
                    scopes: claims.scopes,
                    is_superuser: claims.is_superuser,
                })
            } else {
                None
            }
        });

    // Add user to request extensions if present
    if let Some(user) = auth_user {
        request.extensions_mut().insert(Some(user));
    } else {
        request.extensions_mut().insert(None::<AuthUser>);
    }

    next.run(request).await
}
