use tonic::metadata::MetadataValue;
use tonic::transport::Channel;
use tonic::Request;
use tonic::Code;

use crate::error::BlogClientError;
use crate::proto::blog_service_client::BlogServiceClient;
use crate::proto;
use crate::{AuthResponse, ListPostsResponse, Post, User};

pub struct GrpcBlogClient {
    client: BlogServiceClient<Channel>,
}

impl GrpcBlogClient {
    pub async fn new(addr: &str) -> Result<Self, BlogClientError> {
        let addr = if !addr.starts_with("http") {
            format!("http://{}", addr)
        } else {
            addr.to_string()
        };
        let client = BlogServiceClient::connect(addr).await?;
        Ok(Self { client })
    }

    pub async fn register(
        &mut self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let request = Request::new(proto::RegisterRequest {
            username: username.to_string(),
            email: email.to_string(),
            password: password.to_string(),
        });

        let response = self
            .client
            .register(request)
            .await
            .map_err(map_grpc_error)?
            .into_inner();
        Ok(proto_auth_to_model(response))
    }

    pub async fn login(
        &mut self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let request = Request::new(proto::LoginRequest {
            username: username.to_string(),
            password: password.to_string(),
        });

        let response = self
            .client
            .login(request)
            .await
            .map_err(map_grpc_error)?
            .into_inner();
        Ok(proto_auth_to_model(response))
    }

    pub async fn create_post(
        &self,
        title: &str,
        content: &str,
        token: &str,
    ) -> Result<Post, BlogClientError> {
        let mut client = self.client.clone();
        let mut request = Request::new(proto::CreatePostRequest {
            title: title.to_string(),
            content: content.to_string(),
        });
        add_auth_metadata(&mut request, token)?;

        let response = client
            .create_post(request)
            .await
            .map_err(map_grpc_error)?
            .into_inner();
        response.post.map(proto_post_to_model).ok_or(BlogClientError::NotFound)
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, BlogClientError> {
        let mut client = self.client.clone();
        let request = Request::new(proto::GetPostRequest { id });
        let response = client
            .get_post(request)
            .await
            .map_err(map_grpc_error)?
            .into_inner();
        response.post.map(proto_post_to_model).ok_or(BlogClientError::NotFound)
    }

    pub async fn update_post(
        &self,
        id: i64,
        title: &str,
        content: &str,
        token: &str,
    ) -> Result<Post, BlogClientError> {
        let mut client = self.client.clone();
        let mut request = Request::new(proto::UpdatePostRequest {
            id,
            title: title.to_string(),
            content: content.to_string(),
        });
        add_auth_metadata(&mut request, token)?;

        let response = client
            .update_post(request)
            .await
            .map_err(map_grpc_error)?
            .into_inner();
        response.post.map(proto_post_to_model).ok_or(BlogClientError::NotFound)
    }

    pub async fn delete_post(&self, id: i64, token: &str) -> Result<(), BlogClientError> {
        let mut client = self.client.clone();
        let mut request = Request::new(proto::DeletePostRequest { id });
        add_auth_metadata(&mut request, token)?;

        client
            .delete_post(request)
            .await
            .map_err(map_grpc_error)?;
        Ok(())
    }

    pub async fn list_posts(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<ListPostsResponse, BlogClientError> {
        let mut client = self.client.clone();
        let request = Request::new(proto::ListPostsRequest { limit, offset });
        let response = client
            .list_posts(request)
            .await
            .map_err(map_grpc_error)?
            .into_inner();

        Ok(ListPostsResponse {
            posts: response.posts.into_iter().map(proto_post_to_model).collect(),
            total: response.total,
            limit: response.limit,
            offset: response.offset,
        })
    }
}

fn add_auth_metadata<T>(request: &mut Request<T>, token: &str) -> Result<(), BlogClientError> {
    let value = format!("Bearer {}", token)
        .parse::<MetadataValue<tonic::metadata::Ascii>>()
        .map_err(|e| BlogClientError::InvalidRequest(format!("Invalid token metadata: {}", e)))?;
    request.metadata_mut().insert("authorization", value);
    Ok(())
}

fn proto_auth_to_model(resp: proto::AuthResponse) -> AuthResponse {
    let user = resp.user.map(|u| User {
        id: u.id,
        username: u.username,
        email: u.email,
        created_at: u.created_at,
    }).unwrap_or(User {
        id: 0,
        username: String::new(),
        email: String::new(),
        created_at: String::new(),
    });

    AuthResponse {
        token: resp.token,
        user,
    }
}

fn proto_post_to_model(p: proto::Post) -> Post {
    Post {
        id: p.id,
        title: p.title,
        content: p.content,
        author_id: p.author_id,
        created_at: p.created_at,
        updated_at: p.updated_at,
    }
}

fn map_grpc_error(status: tonic::Status) -> BlogClientError {
    match status.code() {
        Code::InvalidArgument => BlogClientError::InvalidRequest(status.message().to_string()),
        Code::Unauthenticated => BlogClientError::Unauthorized,
        Code::PermissionDenied => BlogClientError::Forbidden,
        Code::NotFound => BlogClientError::NotFound,
        Code::AlreadyExists => BlogClientError::AlreadyExists,
        _ => BlogClientError::Grpc(status),
    }
}
