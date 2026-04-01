use std::sync::Arc;

use actix_web::{dev::ServiceRequest, Error, HttpMessage};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use tracing::warn;

use crate::infrastructure::jwt::JwtService;

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: i64,
    pub username: String,
}

pub async fn jwt_validator(
    req: ServiceRequest,
    credentials: BearerAuth,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    let jwt_service = req
        .app_data::<actix_web::web::Data<Arc<JwtService>>>()
        .cloned();

    let Some(jwt_service) = jwt_service else {
        warn!("JwtService not found in app_data");
        return Err((
            actix_web::error::ErrorInternalServerError("Auth service unavailable"),
            req,
        ));
    };

    match jwt_service.verify_token(credentials.token()) {
        Ok(claims) => {
            req.extensions_mut().insert(AuthenticatedUser {
                user_id: claims.user_id,
                username: claims.username,
            });
            Ok(req)
        }
        Err(_) => {
            warn!("Invalid JWT token");
            Err((actix_web::error::ErrorUnauthorized("Invalid token"), req))
        }
    }
}
