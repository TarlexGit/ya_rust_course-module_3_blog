use std::sync::Arc;

use actix_web::{web, HttpMessage, HttpRequest, HttpResponse};
use actix_web_httpauth::middleware::HttpAuthentication;
use serde::Deserialize;
use tracing::{error, info, warn};

use crate::application::auth_service::AuthService;
use crate::application::blog_service::BlogService;
use crate::domain::error::AppError;
use crate::domain::post::{CreatePostRequest, UpdatePostRequest};
use crate::domain::user::{LoginRequest, RegisterRequest};
use crate::presentation::middleware::{jwt_validator, AuthenticatedUser};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/", web::get().to(index_page));
    cfg.service(
        web::scope("/api")
            .service(
                web::scope("/auth")
                    .route("/register", web::post().to(register))
                    .route("/login", web::post().to(login)),
            )
            .service(
                web::scope("/posts")
                    .route("", web::get().to(list_posts))
                    .route("/{id}", web::get().to(get_post))
                    .service(
                        web::scope("")
                            .wrap(HttpAuthentication::bearer(jwt_validator))
                            .route("", web::post().to(create_post))
                            .route("/{id}", web::put().to(update_post))
                            .route("/{id}", web::delete().to(delete_post)),
                    ),
            ),
    );
}

async fn index_page() -> HttpResponse {
    const PAGE: &str = r##"<!doctype html>
<html lang="ru">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Blog Server API Guide</title>
  <style>
    body { font-family: Arial, sans-serif; margin: 0; background: #f6f8fa; color: #1f2328; }
    .container { max-width: 980px; margin: 24px auto; padding: 0 16px; }
    h1 { margin-bottom: 8px; }
    .hint { color: #59636e; margin-bottom: 24px; }
    .section-title { margin: 0 0 12px; }
    .section-block {
      margin: 20px 0;
      padding: 16px;
      border: 1px solid #d8dee4;
      border-radius: 12px;
      background: #fdfefe;
      box-shadow: 0 1px 2px rgba(27, 31, 36, 0.04);
    }
    .section-block.cargo { border-left: 5px solid #2f81f7; }
    .section-block.curl { border-left: 5px solid #1f883d; }
    .grid { display: grid; grid-template-columns: 1fr; gap: 12px; }
    .card { background: #fff; border: 1px solid #d0d7de; border-radius: 10px; padding: 12px; }
    .card h3 { margin: 0 0 8px; font-size: 16px; }
    .note { font-size: 13px; color: #59636e; margin-bottom: 8px; }
    pre { margin: 0; background: #0d1117; color: #e6edf3; padding: 10px; border-radius: 8px; overflow-x: auto; white-space: pre-wrap; }
    .toolbar { display: flex; justify-content: flex-end; margin-top: 8px; }
    button { border: 1px solid #d0d7de; background: #f6f8fa; border-radius: 8px; padding: 6px 10px; cursor: pointer; }
    button:hover { background: #eef2f6; }
    .ok { color: #116329; font-size: 12px; margin-left: 8px; display: none; }
  </style>
</head>
<body>
  <div class="container">
    <h1>Blog API Test Commands</h1>
    <p class="hint">Набор готовых команд для проверки сервера. Для защищенных операций используйте JWT токен из ответа login/register.</p>

    <div class="section-block cargo">
    <h2 class="section-title">Cargo / CLI</h2>
    <div class="grid">
      <div class="card">
        <h3>Регистрация пользователя</h3>
        <pre id="cmd-cli-register">cargo run --bin blog-cli -- register --username ivan --email ivan@example.com --password secret123</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-cli-register', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Логин пользователя</h3>
        <pre id="cmd-cli-login">cargo run --bin blog-cli -- login --username ivan --password secret123</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-cli-login', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Создать пост (требует JWT)</h3>
        <pre id="cmd-cli-create">cargo run --bin blog-cli -- create --title "Мой первый пост" --content "Содержание поста"</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-cli-create', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Список постов</h3>
        <pre id="cmd-cli-list">cargo run --bin blog-cli -- list --limit 20 --offset 0</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-cli-list', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Обновить пост (требует JWT, автор поста)</h3>
        <pre id="cmd-cli-update">cargo run --bin blog-cli -- update --id 1 --title "Обновлённый заголовок" --content "Новое содержание"</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-cli-update', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Удалить пост (требует JWT, автор поста)</h3>
        <pre id="cmd-cli-delete">cargo run --bin blog-cli -- delete --id 1</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-cli-delete', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
    </div>
    </div>

    <div class="section-block curl">
    <h2 class="section-title">cURL / HTTP API</h2>
    <div class="grid">
      <div class="card">
        <h3>Register</h3>
        <pre id="cmd-curl-register">curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"test","email":"test@example.com","password":"password123"}'</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-register', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Login</h3>
        <pre id="cmd-curl-login">curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"test","password":"password123"}'</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-login', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Сохранить JWT в переменную</h3>
        <pre id="cmd-curl-token">TOKEN="&lt;jwt_token_from_login_or_register&gt;"</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-token', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Create post (JWT required)</h3>
        <pre id="cmd-curl-create">curl -X POST http://localhost:8080/api/posts \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"title":"Test Post","content":"Hello World"}'</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-create', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Get post</h3>
        <pre id="cmd-curl-get">curl http://localhost:8080/api/posts/1</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-get', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>List posts</h3>
        <pre id="cmd-curl-list">curl "http://localhost:8080/api/posts?limit=10&offset=0"</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-list', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Update post (JWT required, author only)</h3>
        <pre id="cmd-curl-update">curl -X PUT http://localhost:8080/api/posts/1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"title":"Updated Title","content":"Updated Content"}'</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-update', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
      <div class="card">
        <h3>Delete post (JWT required, author only)</h3>
        <pre id="cmd-curl-delete">curl -X DELETE http://localhost:8080/api/posts/1 \
  -H "Authorization: Bearer $TOKEN"</pre>
        <div class="toolbar"><button onclick="copyCmd('cmd-curl-delete', this)">Скопировать</button><span class="ok">Скопировано</span></div>
      </div>
    </div>
    </div>
  </div>

  <script>
    async function copyCmd(id, btn) {
      const text = document.getElementById(id).innerText;
      try {
        await navigator.clipboard.writeText(text);
      } catch (e) {
        const ta = document.createElement('textarea');
        ta.value = text;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand('copy');
        document.body.removeChild(ta);
      }
      const mark = btn.nextElementSibling;
      mark.style.display = 'inline';
      setTimeout(() => { mark.style.display = 'none'; }, 1200);
    }
  </script>
</body>
</html>
"##;

    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(PAGE)
}

async fn register(
    auth_service: web::Data<Arc<AuthService>>,
    body: web::Json<RegisterRequest>,
) -> HttpResponse {
    match auth_service.register(&body.username, &body.email, &body.password).await {
        Ok(response) => HttpResponse::Created().json(response),
        Err(AppError::UserAlreadyExists) => {
            HttpResponse::Conflict().json(serde_json::json!({"error": "User already exists"}))
        }
        Err(e) => {
            error!("Register error: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Internal server error"}))
        }
    }
}

async fn login(
    auth_service: web::Data<Arc<AuthService>>,
    body: web::Json<LoginRequest>,
) -> HttpResponse {
    match auth_service.login(&body.username, &body.password).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(AppError::InvalidCredentials) => {
            warn!(username = %body.username, "Login failed: invalid credentials");
            HttpResponse::Unauthorized().json(serde_json::json!({"error": "Invalid credentials"}))
        }
        Err(e) => {
            error!("Login error: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Internal server error"}))
        }
    }
}

async fn create_post(
    req: HttpRequest,
    blog_service: web::Data<Arc<BlogService>>,
    body: web::Json<CreatePostRequest>,
) -> HttpResponse {
    let Some(user) = req.extensions().get::<AuthenticatedUser>().cloned() else {
        error!("Create post: missing authenticated user in request extensions");
        return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Unauthorized"}));
    };
    info!(user_id = user.user_id, username = %user.username, "Create post request");

    match blog_service.create_post(&body.title, &body.content, user.user_id).await {
        Ok(post) => HttpResponse::Created().json(post),
        Err(e) => {
            error!("Create post error: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Internal server error"}))
        }
    }
}

async fn get_post(
    blog_service: web::Data<Arc<BlogService>>,
    path: web::Path<i64>,
) -> HttpResponse {
    let id = path.into_inner();
    match blog_service.get_post(id).await {
        Ok(post) => HttpResponse::Ok().json(post),
        Err(AppError::PostNotFound) => {
            HttpResponse::NotFound().json(serde_json::json!({"error": "Post not found"}))
        }
        Err(e) => {
            error!("Get post error: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Internal server error"}))
        }
    }
}

async fn update_post(
    req: HttpRequest,
    blog_service: web::Data<Arc<BlogService>>,
    path: web::Path<i64>,
    body: web::Json<UpdatePostRequest>,
) -> HttpResponse {
    let Some(user) = req.extensions().get::<AuthenticatedUser>().cloned() else {
        error!("Update post: missing authenticated user in request extensions");
        return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Unauthorized"}));
    };
    info!(user_id = user.user_id, username = %user.username, post_id = *path, "Update post request");
    let id = path.into_inner();

    match blog_service.update_post(id, &body.title, &body.content, user.user_id).await {
        Ok(post) => HttpResponse::Ok().json(post),
        Err(AppError::PostNotFound) => {
            HttpResponse::NotFound().json(serde_json::json!({"error": "Post not found"}))
        }
        Err(AppError::Forbidden) => {
            warn!(user_id = user.user_id, post_id = id, "Update forbidden: requester is not author");
            HttpResponse::Forbidden().json(serde_json::json!({"error": "Forbidden"}))
        }
        Err(e) => {
            error!("Update post error: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Internal server error"}))
        }
    }
}

async fn delete_post(
    req: HttpRequest,
    blog_service: web::Data<Arc<BlogService>>,
    path: web::Path<i64>,
) -> HttpResponse {
    let Some(user) = req.extensions().get::<AuthenticatedUser>().cloned() else {
        error!("Delete post: missing authenticated user in request extensions");
        return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Unauthorized"}));
    };
    info!(user_id = user.user_id, username = %user.username, post_id = *path, "Delete post request");
    let id = path.into_inner();

    match blog_service.delete_post(id, user.user_id).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(AppError::PostNotFound) => {
            HttpResponse::NotFound().json(serde_json::json!({"error": "Post not found"}))
        }
        Err(AppError::Forbidden) => {
            warn!(user_id = user.user_id, post_id = id, "Delete forbidden: requester is not author");
            HttpResponse::Forbidden().json(serde_json::json!({"error": "Forbidden"}))
        }
        Err(e) => {
            error!("Delete post error: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Internal server error"}))
        }
    }
}

#[derive(Deserialize)]
pub struct ListPostsQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

async fn list_posts(
    blog_service: web::Data<Arc<BlogService>>,
    query: web::Query<ListPostsQuery>,
) -> HttpResponse {
    let limit = query.limit.unwrap_or(10);
    let offset = query.offset.unwrap_or(0);

    match blog_service.list_posts(limit, offset).await {
        Ok((posts, total)) => HttpResponse::Ok().json(serde_json::json!({
            "posts": posts,
            "total": total,
            "limit": limit,
            "offset": offset,
        })),
        Err(e) => {
            error!("List posts error: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "Internal server error"}))
        }
    }
}
