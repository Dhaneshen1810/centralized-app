use axum::{
    body::Body,
    extract::{Json, Request},
    http::{self, Response, StatusCode},
    middleware::Next,
    response::IntoResponse,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::schema::{AuthResponse, LoginUserSchema, User};

#[derive(Serialize, Deserialize, Debug)]
pub struct Claims {
    pub sub: String, // user_id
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

pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    hash(password, DEFAULT_COST)
}

pub fn verify_password(password: &str, password_hash: &str) -> Result<bool, bcrypt::BcryptError> {
    verify(password, password_hash)
}

pub fn encode_jwt(user_id: String) -> Result<String, StatusCode> {
    let secret = std::env::var("JWT_SECRET").map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let now = Utc::now();
    let exp = (now + Duration::hours(24)).timestamp() as usize;
    let iat = now.timestamp() as usize;

    let claims = Claims {
        sub: user_id,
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

pub fn generate_refresh_token() -> String {
    Uuid::new_v4().to_string()
}

pub async fn authorize(mut req: Request, next: Next) -> Result<Response<Body>, AuthError> {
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

    let current_user = retrieve_user_by_id(&token_data.claims.sub)
        .await
        .ok_or(AuthError {
            message: "You are not an authorized user".to_string(),
            status_code: StatusCode::UNAUTHORIZED,
        })?;

    req.extensions_mut().insert(current_user);

    Ok(next.run(req).await)
}

pub async fn sign_in(
    Json(user_data): Json<LoginUserSchema>,
) -> Result<Json<AuthResponse>, StatusCode> {
    let user = retrieve_user_by_email(&user_data.email)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let is_valid_password = verify_password(&user_data.password, &user.password_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !is_valid_password {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let access_token = encode_jwt(user.id.clone())?;
    let refresh_token = generate_refresh_token();

    Ok(Json(AuthResponse {
        access_token,
        refresh_token,
    }))
}

// Replace this with your real DB function
async fn retrieve_user_by_email(email: &str) -> Option<User> {
    Some(User {
        id: "user_123".to_string(),
        email: email.to_string(),
        password_hash: "$2b$12$Gwf0uvxH3L7JLfo0CC/NCOoijK2vQ/wbgP.LeNup8vj6gg31IiFkm".to_string(),
        created_at: Utc::now(),
    })
}

// Replace this with your real DB function
async fn retrieve_user_by_id(user_id: &str) -> Option<User> {
    Some(User {
        id: user_id.to_string(),
        email: "myemail@gmail.com".to_string(),
        password_hash: "$2b$12$Gwf0uvxH3L7JLfo0CC/NCOoijK2vQ/wbgP.LeNup8vj6gg31IiFkm".to_string(),
        created_at: Utc::now(),
    })
}
