mod domain;
mod application;
mod data;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer, middleware::Logger};
use tonic::transport::Server as TonicServer;
use tracing::info;

use crate::application::{auth_service::{AuthService, UserRepository}, blog_service::{BlogService, PostRepository}};
use crate::data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository};
use crate::infrastructure::{database, jwt::JwtService, logging};
use crate::presentation::{grpc_service::BlogGrpcService, http_handlers};

pub mod proto {
    tonic::include_proto!("blog");
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    logging::init();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    let jwt_secret = std::env::var("JWT_SECRET")
        .expect("JWT_SECRET must be set");

    let pool = database::create_pool(&database_url).await?;
    database::run_migrations(&pool).await?;
    info!("Database connected and migrations applied");

    let jwt_service = Arc::new(JwtService::new(&jwt_secret));
    let user_repo: Arc<dyn UserRepository> = Arc::new(PostgresUserRepository::new(pool.clone()));
    let post_repo: Arc<dyn PostRepository> = Arc::new(PostgresPostRepository::new(pool.clone()));

    let auth_service = Arc::new(AuthService::new(
        user_repo.clone(),
        jwt_service.clone(),
    ));
    let blog_service = Arc::new(BlogService::new(post_repo.clone()));

    let auth_service_grpc = auth_service.clone();
    let blog_service_grpc = blog_service.clone();
    let jwt_service_grpc = jwt_service.clone();

    let auth_service_http = auth_service.clone();
    let blog_service_http = blog_service.clone();
    let jwt_service_http = jwt_service.clone();

    let grpc_handle = tokio::spawn(async move {
        let addr = "0.0.0.0:50051"
            .parse()
            .map_err(|e| anyhow::anyhow!("Invalid gRPC bind address: {}", e))?;
        let grpc_service = BlogGrpcService::new(
            auth_service_grpc,
            blog_service_grpc,
            jwt_service_grpc,
        );
        info!("gRPC server listening on {}", addr);
        TonicServer::builder()
            .add_service(proto::blog_service_server::BlogServiceServer::new(grpc_service))
            .serve(addr)
            .await
            .map_err(|e| anyhow::anyhow!("gRPC server error: {}", e))
    });

    let http_handle = tokio::spawn(async move {
        let server = HttpServer::new(move || {
            let cors = Cors::default()
                .allow_any_origin()
                .allow_any_method()
                .allow_any_header()
                .max_age(3600);

            App::new()
                .wrap(cors)
                .wrap(Logger::default())
                .app_data(web::Data::new(auth_service_http.clone()))
                .app_data(web::Data::new(blog_service_http.clone()))
                .app_data(web::Data::new(jwt_service_http.clone()))
                .configure(http_handlers::configure)
        })
        .bind("0.0.0.0:8080")?
        .run();

        info!("HTTP server listening on 0.0.0.0:8080");
        server.await.map_err(|e| anyhow::anyhow!("HTTP server error: {}", e))
    });

    tokio::select! {
        res = grpc_handle => {
            res??;
        }
        res = http_handle => {
            res??;
        }
    }

    Ok(())
}
