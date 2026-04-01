pub mod error;
pub mod grpc_client;
pub mod http_client;

use serde::{Deserialize, Serialize};

use crate::error::BlogClientError;
use crate::grpc_client::GrpcBlogClient;
use crate::http_client::HttpBlogClient;

pub mod proto {
    tonic::include_proto!("blog");
}

#[derive(Debug, Clone)]
pub enum Transport {
    Http(String),
    Grpc(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPostsResponse {
    pub posts: Vec<Post>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

enum ClientInner {
    Http(HttpBlogClient),
    Grpc(GrpcBlogClient),
}

pub struct BlogClient {
    inner: ClientInner,
    token: Option<String>,
}

impl BlogClient {
    pub async fn new(transport: Transport) -> Result<Self, BlogClientError> {
        let inner = match transport {
            Transport::Http(base_url) => ClientInner::Http(HttpBlogClient::new(&base_url)),
            Transport::Grpc(addr) => {
                ClientInner::Grpc(GrpcBlogClient::new(&addr).await?)
            }
        };
        Ok(Self { inner, token: None })
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub fn get_token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub async fn register(
        &mut self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let resp = match &mut self.inner {
            ClientInner::Http(c) => c.register(username, email, password).await?,
            ClientInner::Grpc(c) => c.register(username, email, password).await?,
        };
        self.token = Some(resp.token.clone());
        Ok(resp)
    }

    pub async fn login(
        &mut self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let resp = match &mut self.inner {
            ClientInner::Http(c) => c.login(username, password).await?,
            ClientInner::Grpc(c) => c.login(username, password).await?,
        };
        self.token = Some(resp.token.clone());
        Ok(resp)
    }

    pub async fn create_post(
        &self,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        let token = self.token.as_deref().ok_or(BlogClientError::Unauthorized)?;
        match &self.inner {
            ClientInner::Http(c) => c.create_post(title, content, token).await,
            ClientInner::Grpc(c) => c.create_post(title, content, token).await,
        }
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, BlogClientError> {
        match &self.inner {
            ClientInner::Http(c) => c.get_post(id).await,
            ClientInner::Grpc(c) => c.get_post(id).await,
        }
    }

    pub async fn update_post(
        &self,
        id: i64,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        let token = self.token.as_deref().ok_or(BlogClientError::Unauthorized)?;
        match &self.inner {
            ClientInner::Http(c) => c.update_post(id, title, content, token).await,
            ClientInner::Grpc(c) => c.update_post(id, title, content, token).await,
        }
    }

    pub async fn delete_post(&self, id: i64) -> Result<(), BlogClientError> {
        let token = self.token.as_deref().ok_or(BlogClientError::Unauthorized)?;
        match &self.inner {
            ClientInner::Http(c) => c.delete_post(id, token).await,
            ClientInner::Grpc(c) => c.delete_post(id, token).await,
        }
    }

    pub async fn list_posts(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<ListPostsResponse, BlogClientError> {
        match &self.inner {
            ClientInner::Http(c) => c.list_posts(limit, offset).await,
            ClientInner::Grpc(c) => c.list_posts(limit, offset).await,
        }
    }
}
