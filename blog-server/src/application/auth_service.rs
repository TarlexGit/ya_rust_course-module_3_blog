use std::sync::Arc;

use async_trait::async_trait;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use tracing::info;

use crate::domain::error::AppError;
use crate::domain::user::{AuthResponse, User, UserResponse};
use crate::infrastructure::jwt::JwtService;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, username: &str, email: &str, password_hash: &str) -> Result<User, AppError>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError>;
}

pub struct AuthService {
    user_repo: Arc<dyn UserRepository>,
    jwt_service: Arc<JwtService>,
}

impl AuthService {
    pub fn new(user_repo: Arc<dyn UserRepository>, jwt_service: Arc<JwtService>) -> Self {
        Self { user_repo, jwt_service }
    }

    pub async fn register(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, AppError> {
        let password_hash = hash_password(password)?;

        let user = self.user_repo.create(username, email, &password_hash).await?;
        let token = self.jwt_service.generate_token(user.id, &user.username)?;

        info!(user_id = user.id, username = %user.username, "User registered");

        Ok(AuthResponse {
            token,
            user: UserResponse::from(user),
        })
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<AuthResponse, AppError> {
        let user = self
            .user_repo
            .find_by_username(username)
            .await?
            .ok_or(AppError::InvalidCredentials)?;

        verify_password(password, &user.password_hash)?;

        let token = self.jwt_service.generate_token(user.id, &user.username)?;

        info!(user_id = user.id, username = %user.username, "User logged in");

        Ok(AuthResponse {
            token,
            user: UserResponse::from(user),
        })
    }
}

fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::PasswordHash(e.to_string()))
}

fn verify_password(password: &str, hash: &str) -> Result<(), AppError> {
    let parsed_hash =
        PasswordHash::new(hash).map_err(|e| AppError::PasswordHash(e.to_string()))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::InvalidCredentials)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tokio::sync::Mutex;

    struct MockUserRepository {
        users_by_username: Mutex<HashMap<String, User>>,
        next_id: Mutex<i64>,
    }

    impl MockUserRepository {
        fn new() -> Self {
            Self {
                users_by_username: Mutex::new(HashMap::new()),
                next_id: Mutex::new(1),
            }
        }
    }

    #[async_trait]
    impl UserRepository for MockUserRepository {
        async fn create(&self, username: &str, email: &str, password_hash: &str) -> Result<User, AppError> {
            let mut users = self.users_by_username.lock().await;
            if users.contains_key(username) || users.values().any(|u| u.email == email) {
                return Err(AppError::UserAlreadyExists);
            }

            let mut next_id = self.next_id.lock().await;
            let user = User {
                id: *next_id,
                username: username.to_string(),
                email: email.to_string(),
                password_hash: password_hash.to_string(),
                created_at: chrono::Utc::now(),
            };
            *next_id += 1;
            users.insert(username.to_string(), user.clone());
            Ok(user)
        }

        async fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError> {
            let users = self.users_by_username.lock().await;
            Ok(users.get(username).cloned())
        }
    }

    #[tokio::test]
    async fn register_success_and_token_issued() {
        let repo: Arc<dyn UserRepository> = Arc::new(MockUserRepository::new());
        let jwt = Arc::new(JwtService::new("very-strong-secret-key-min-32-chars"));
        let service = AuthService::new(repo, jwt);

        let result = service
            .register("alice", "alice@example.com", "password123")
            .await
            .expect("register should succeed");

        assert!(!result.token.is_empty());
        assert_eq!(result.user.username, "alice");
        assert_eq!(result.user.email, "alice@example.com");
    }

    #[tokio::test]
    async fn login_success_with_valid_password() {
        let repo: Arc<dyn UserRepository> = Arc::new(MockUserRepository::new());
        let jwt = Arc::new(JwtService::new("very-strong-secret-key-min-32-chars"));
        let service = AuthService::new(repo, jwt);

        service
            .register("bob", "bob@example.com", "secret")
            .await
            .expect("register should succeed");

        let result = service.login("bob", "secret").await.expect("login should succeed");
        assert!(!result.token.is_empty());
        assert_eq!(result.user.username, "bob");
    }

    #[tokio::test]
    async fn login_fails_with_invalid_credentials() {
        let repo: Arc<dyn UserRepository> = Arc::new(MockUserRepository::new());
        let jwt = Arc::new(JwtService::new("very-strong-secret-key-min-32-chars"));
        let service = AuthService::new(repo, jwt);

        service
            .register("carol", "carol@example.com", "secret")
            .await
            .expect("register should succeed");

        let err = service.login("carol", "wrong-password").await.err().expect("should fail");
        assert!(matches!(err, AppError::InvalidCredentials));
    }
}
