use std::sync::Arc;

use tonic::{Request, Response, Status};
use tracing::error;

use crate::application::auth_service::AuthService;
use crate::application::blog_service::BlogService;
use crate::domain::error::AppError;
use crate::infrastructure::jwt::JwtService;
use crate::proto::{
    blog_service_server, AuthResponse as ProtoAuthResponse, CreatePostRequest, DeletePostRequest,
    DeletePostResponse, GetPostRequest, ListPostsRequest, ListPostsResponse, LoginRequest,
    Post as ProtoPost, PostResponse, RegisterRequest, UpdatePostRequest, User as ProtoUser,
};

pub struct BlogGrpcService {
    auth_service: Arc<AuthService>,
    blog_service: Arc<BlogService>,
    jwt_service: Arc<JwtService>,
}

impl BlogGrpcService {
    pub fn new(
        auth_service: Arc<AuthService>,
        blog_service: Arc<BlogService>,
        jwt_service: Arc<JwtService>,
    ) -> Self {
        Self {
            auth_service,
            blog_service,
            jwt_service,
        }
    }

    fn extract_user_id(&self, req: &Request<impl std::fmt::Debug>) -> Result<(i64, String), Status> {
        let token = req
            .metadata()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or_else(|| Status::unauthenticated("Missing or invalid authorization header"))?;

        let claims = self
            .jwt_service
            .verify_token(token)
            .map_err(|_| Status::unauthenticated("Invalid token"))?;

        Ok((claims.user_id, claims.username))
    }
}

fn app_error_to_status(e: AppError) -> Status {
    match e {
        AppError::UserAlreadyExists => Status::already_exists("User already exists"),
        AppError::InvalidCredentials => Status::unauthenticated("Invalid credentials"),
        AppError::PostNotFound => Status::not_found("Post not found"),
        AppError::Forbidden => Status::permission_denied("Forbidden"),
        other => {
            error!("Internal error: {}", other);
            Status::internal("Internal server error")
        }
    }
}

fn domain_post_to_proto(post: &crate::domain::post::Post) -> ProtoPost {
    ProtoPost {
        id: post.id,
        title: post.title.clone(),
        content: post.content.clone(),
        author_id: post.author_id,
        created_at: post.created_at.to_rfc3339(),
        updated_at: post.updated_at.to_rfc3339(),
    }
}

#[tonic::async_trait]
impl blog_service_server::BlogService for BlogGrpcService {
    async fn register(
        &self,
        request: Request<RegisterRequest>,
    ) -> Result<Response<ProtoAuthResponse>, Status> {
        let req = request.into_inner();
        let result = self
            .auth_service
            .register(&req.username, &req.email, &req.password)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(ProtoAuthResponse {
            token: result.token,
            user: Some(ProtoUser {
                id: result.user.id,
                username: result.user.username,
                email: result.user.email,
                created_at: result.user.created_at.to_rfc3339(),
            }),
        }))
    }

    async fn login(
        &self,
        request: Request<LoginRequest>,
    ) -> Result<Response<ProtoAuthResponse>, Status> {
        let req = request.into_inner();
        let result = self
            .auth_service
            .login(&req.username, &req.password)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(ProtoAuthResponse {
            token: result.token,
            user: Some(ProtoUser {
                id: result.user.id,
                username: result.user.username,
                email: result.user.email,
                created_at: result.user.created_at.to_rfc3339(),
            }),
        }))
    }

    async fn create_post(
        &self,
        request: Request<CreatePostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let (user_id, _) = self.extract_user_id(&request)?;
        let req = request.into_inner();

        let post = self
            .blog_service
            .create_post(&req.title, &req.content, user_id)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(domain_post_to_proto(&post)),
        }))
    }

    async fn get_post(
        &self,
        request: Request<GetPostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let req = request.into_inner();
        let post = self
            .blog_service
            .get_post(req.id)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(domain_post_to_proto(&post)),
        }))
    }

    async fn update_post(
        &self,
        request: Request<UpdatePostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let (user_id, _) = self.extract_user_id(&request)?;
        let req = request.into_inner();

        let post = self
            .blog_service
            .update_post(req.id, &req.title, &req.content, user_id)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(domain_post_to_proto(&post)),
        }))
    }

    async fn delete_post(
        &self,
        request: Request<DeletePostRequest>,
    ) -> Result<Response<DeletePostResponse>, Status> {
        let (user_id, _) = self.extract_user_id(&request)?;
        let req = request.into_inner();

        self.blog_service
            .delete_post(req.id, user_id)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(DeletePostResponse {}))
    }

    async fn list_posts(
        &self,
        request: Request<ListPostsRequest>,
    ) -> Result<Response<ListPostsResponse>, Status> {
        let req = request.into_inner();
        let limit = if req.limit > 0 { req.limit } else { 10 };
        let offset = if req.offset >= 0 { req.offset } else { 0 };

        let (posts, total) = self
            .blog_service
            .list_posts(limit, offset)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(ListPostsResponse {
            posts: posts.iter().map(domain_post_to_proto).collect(),
            total,
            limit,
            offset,
        }))
    }
}
