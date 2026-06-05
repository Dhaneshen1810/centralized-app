use axum::{
    body::Body,
    extract::{Json, Request, State},
    http::{self, Response, StatusCode},
    middleware::Next,
    response::IntoResponse,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    db,
    schema::{
        AuthResponse, LoginUserSchema, SignUpResponse, SignUpUserSchema, TokenExchangeSchema,
    },
    state::AppState,
};

const ACCEPTED_CLIENT_IDS: [&str; 2] = ["expenses", "workout"];

#[derive(Serialize, Deserialize, Debug)]
pub struct Claims {
    pub sub: String,
    pub sid: String,
    pub exp: usize,
    pub iat: usize,
}

pub struct AuthError {
    pub message: String,
    pub status_code: StatusCode,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response<Body> {
        let body = Json(json!({
            "error": self.message,
        }));

        (self.status_code, body).into_response()
    }
}

pub fn hash_pin(pin: &str) -> Result<String, bcrypt::BcryptError> {
    hash(pin, DEFAULT_COST)
}

pub fn verify_pin(pin: &str, pin_hash: &str) -> Result<bool, bcrypt::BcryptError> {
    verify(pin, pin_hash)
}

pub fn validate_name(name: &str) -> Result<String, AuthError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AuthError {
            message: "Name is required".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        });
    }
    if name.len() > 255 {
        return Err(AuthError {
            message: "Name must be at most 255 characters".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        });
    }
    Ok(name.to_string())
}

pub fn validate_pin(pin: &str) -> Result<(), AuthError> {
    if pin.len() < 4 || pin.len() > 6 {
        return Err(AuthError {
            message: "PIN must be between 4 and 6 digits".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        });
    }
    if !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AuthError {
            message: "PIN must contain only digits".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        });
    }
    Ok(())
}

pub fn validate_client_id(client_id: &str) -> Result<String, AuthError> {
    let client_id = client_id.trim();

    if ACCEPTED_CLIENT_IDS.contains(&client_id) {
        return Ok(client_id.to_string());
    }

    Err(AuthError {
        message: "Unknown client application".to_string(),
        status_code: StatusCode::BAD_REQUEST,
    })
}

pub fn encode_jwt(
    user_id: Uuid,
    session_id: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<String, StatusCode> {
    let secret = std::env::var("JWT_SECRET").map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let now = Utc::now();
    let exp = expires_at.timestamp() as usize;
    let iat = now.timestamp() as usize;

    let claims = Claims {
        sub: user_id.to_string(),
        sid: session_id.to_string(),
        exp,
        iat,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub fn decode_jwt(jwt: &str) -> Result<TokenData<Claims>, StatusCode> {
    let secret = std::env::var("JWT_SECRET").map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    decode(
        jwt,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    )
    .map_err(|_| StatusCode::UNAUTHORIZED)
}

pub async fn authorize(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response<Body>, AuthError> {
    let auth_header = req
        .headers()
        .get(http::header::AUTHORIZATION)
        .ok_or(AuthError {
            message: "Please add the JWT token to the header".to_string(),
            status_code: StatusCode::FORBIDDEN,
        })?
        .to_str()
        .map_err(|_| AuthError {
            message: "Invalid authorization header".to_string(),
            status_code: StatusCode::FORBIDDEN,
        })?;

    let mut header_parts = auth_header.split_whitespace();

    let bearer = header_parts.next();
    let token = header_parts.next();

    if bearer != Some("Bearer") {
        return Err(AuthError {
            message: "Invalid auth scheme".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        });
    }

    let token = token.ok_or(AuthError {
        message: "Missing token".to_string(),
        status_code: StatusCode::UNAUTHORIZED,
    })?;

    let token_data = decode_jwt(token).map_err(|_| AuthError {
        message: "Unable to decode token".to_string(),
        status_code: StatusCode::UNAUTHORIZED,
    })?;

    let user_id = Uuid::parse_str(&token_data.claims.sub).map_err(|_| AuthError {
        message: "Invalid token subject".to_string(),
        status_code: StatusCode::UNAUTHORIZED,
    })?;

    let session_id = Uuid::parse_str(&token_data.claims.sid).map_err(|_| AuthError {
        message: "Invalid token session".to_string(),
        status_code: StatusCode::UNAUTHORIZED,
    })?;

    let session = db::find_session_by_id(&state.db, session_id)
        .await
        .map_err(|_| AuthError {
            message: "Database error".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?
        .ok_or(AuthError {
            message: "Session not found".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        })?;

    if session.user_id != user_id || session.expires_at <= Utc::now() {
        return Err(AuthError {
            message: "Session expired or invalid".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        });
    }

    let current_user = db::find_user_by_id(&state.db, user_id)
        .await
        .map_err(|_| AuthError {
            message: "Database error".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?
        .ok_or(AuthError {
            message: "You are not an authorized user".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        })?;

    req.extensions_mut().insert(current_user);

    Ok(next.run(req).await)
}

pub async fn sign_up(
    State(state): State<AppState>,
    Json(payload): Json<SignUpUserSchema>,
) -> Result<Json<SignUpResponse>, AuthError> {
    let name = validate_name(&payload.name)?;
    validate_pin(&payload.pin)?;

    if db::find_user_by_name(&state.db, &name)
        .await
        .map_err(|_| AuthError {
            message: "Database error".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?
        .is_some()
    {
        return Err(AuthError {
            message: "A user with this name already exists".to_string(),
            status_code: StatusCode::CONFLICT,
        });
    }

    let pin_hash = hash_pin(&payload.pin).map_err(|_| AuthError {
        message: "Failed to hash PIN".to_string(),
        status_code: StatusCode::INTERNAL_SERVER_ERROR,
    })?;

    let user = db::insert_user(&state.db, &name, &pin_hash)
        .await
        .map_err(|e| {
            if let sqlx::Error::Database(db_err) = &e {
                if db_err.constraint().is_some() {
                    return AuthError {
                        message: "A user with this name already exists".to_string(),
                        status_code: StatusCode::CONFLICT,
                    };
                }
            }
            AuthError {
                message: "Database error".to_string(),
                status_code: StatusCode::INTERNAL_SERVER_ERROR,
            }
        })?;

    Ok(Json(SignUpResponse {
        id: user.id,
        name: user.name,
        created_at: user.created_at,
    }))
}

pub async fn sign_in(
    State(state): State<AppState>,
    Json(user_data): Json<LoginUserSchema>,
) -> Result<Json<AuthResponse>, AuthError> {
    let name = validate_name(&user_data.name)?;
    validate_pin(&user_data.pin)?;

    let user = db::find_user_by_name(&state.db, &name)
        .await
        .map_err(|_| AuthError {
            message: "Database error".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?
        .ok_or(AuthError {
            message: "Invalid name or PIN".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        })?;

    let is_valid_pin = verify_pin(&user_data.pin, &user.pin_hash).map_err(|_| AuthError {
        message: "Failed to verify PIN".to_string(),
        status_code: StatusCode::INTERNAL_SERVER_ERROR,
    })?;

    if !is_valid_pin {
        return Err(AuthError {
            message: "Invalid name or PIN".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        });
    }

    let expires_at = Utc::now() + Duration::hours(24);
    let session = db::insert_session(&state.db, user.id, expires_at)
        .await
        .map_err(|_| AuthError {
            message: "Failed to create session".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    let access_token =
        encode_jwt(user.id, session.id, session.expires_at).map_err(|_| AuthError {
            message: "Failed to create access token".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    let code = if let Some(client_id) = user_data.client_id {
        let client_id = validate_client_id(&client_id)?;
        let code_expires_at = Utc::now() + Duration::minutes(5);
        let authorization_code = db::insert_authorization_code(
            &state.db,
            &client_id,
            user.id,
            session.id,
            code_expires_at,
        )
        .await
        .map_err(|_| AuthError {
            message: "Failed to create authorization code".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?;

        Some(authorization_code.code.to_string())
    } else {
        None
    };

    Ok(Json(AuthResponse {
        access_token,
        refresh_token: session.id.to_string(),
        code,
    }))
}

pub async fn exchange_token(
    State(state): State<AppState>,
    Json(payload): Json<TokenExchangeSchema>,
) -> Result<Json<AuthResponse>, AuthError> {
    let client_id = validate_client_id(&payload.client_id)?;
    let code = Uuid::parse_str(&payload.code).map_err(|_| AuthError {
        message: "Invalid authorization code".to_string(),
        status_code: StatusCode::BAD_REQUEST,
    })?;

    let authorization_code = db::consume_authorization_code(&state.db, &client_id, code)
        .await
        .map_err(|_| AuthError {
            message: "Database error".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?
        .ok_or(AuthError {
            message: "Invalid or expired authorization code".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        })?;

    let session = db::find_session_by_id(&state.db, authorization_code.session_id)
        .await
        .map_err(|_| AuthError {
            message: "Database error".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?
        .ok_or(AuthError {
            message: "Session not found".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        })?;

    if session.user_id != authorization_code.user_id || session.expires_at <= Utc::now() {
        return Err(AuthError {
            message: "Session expired or invalid".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        });
    }

    let access_token =
        encode_jwt(session.user_id, session.id, session.expires_at).map_err(|_| AuthError {
            message: "Failed to create access token".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok(Json(AuthResponse {
        access_token,
        refresh_token: session.id.to_string(),
        code: None,
    }))
}
