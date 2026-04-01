use reqwest::Client;
use serde_json::json;

use crate::error::BlogClientError;
use crate::{AuthResponse, ListPostsResponse, Post};

pub struct HttpBlogClient {
    client: Client,
    base_url: String,
}

impl HttpBlogClient {
    pub fn new(base_url: &str) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    pub async fn register(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let resp = self
            .client
            .post(format!("{}/api/auth/register", self.base_url))
            .json(&json!({
                "username": username,
                "email": email,
                "password": password,
            }))
            .send()
            .await?;

        handle_response(resp).await
    }

    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let resp = self
            .client
            .post(format!("{}/api/auth/login", self.base_url))
            .json(&json!({
                "username": username,
                "password": password,
            }))
            .send()
            .await?;

        handle_response(resp).await
    }

    pub async fn create_post(
        &self,
        title: &str,
        content: &str,
        token: &str,
    ) -> Result<Post, BlogClientError> {
        let resp = self
            .client
            .post(format!("{}/api/posts", self.base_url))
            .bearer_auth(token)
            .json(&json!({
                "title": title,
                "content": content,
            }))
            .send()
            .await?;

        handle_response(resp).await
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, BlogClientError> {
        let resp = self
            .client
            .get(format!("{}/api/posts/{}", self.base_url, id))
            .send()
            .await?;

        handle_response(resp).await
    }

    pub async fn update_post(
        &self,
        id: i64,
        title: &str,
        content: &str,
        token: &str,
    ) -> Result<Post, BlogClientError> {
        let resp = self
            .client
            .put(format!("{}/api/posts/{}", self.base_url, id))
            .bearer_auth(token)
            .json(&json!({
                "title": title,
                "content": content,
            }))
            .send()
            .await?;

        handle_response(resp).await
    }

    pub async fn delete_post(&self, id: i64, token: &str) -> Result<(), BlogClientError> {
        let resp = self
            .client
            .delete(format!("{}/api/posts/{}", self.base_url, id))
            .bearer_auth(token)
            .send()
            .await?;

        if resp.status().is_success() {
            return Ok(());
        }

        map_http_error(resp).await
    }

    pub async fn list_posts(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<ListPostsResponse, BlogClientError> {
        let resp = self
            .client
            .get(format!("{}/api/posts", self.base_url))
            .query(&[("limit", limit), ("offset", offset)])
            .send()
            .await?;

        handle_response(resp).await
    }
}

async fn handle_response<T: serde::de::DeserializeOwned>(
    resp: reqwest::Response,
) -> Result<T, BlogClientError> {
    if resp.status().is_success() {
        let body = resp.json::<T>().await?;
        return Ok(body);
    }

    map_http_error(resp).await
}

async fn map_http_error<T>(resp: reqwest::Response) -> Result<T, BlogClientError> {
    let status = resp.status().as_u16();
    let message = resp.text().await.unwrap_or_default();

    match status {
        400 => Err(BlogClientError::InvalidRequest(message)),
        401 => Err(BlogClientError::Unauthorized),
        403 => Err(BlogClientError::Forbidden),
        404 => Err(BlogClientError::NotFound),
        409 => Err(BlogClientError::AlreadyExists),
        _ => Err(BlogClientError::ServerError { status, message }),
    }
}
