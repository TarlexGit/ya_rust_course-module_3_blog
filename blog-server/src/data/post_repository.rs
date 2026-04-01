use async_trait::async_trait;
use sqlx::PgPool;

use crate::application::blog_service::PostRepository;
use crate::domain::error::AppError;
use crate::domain::post::Post;

pub struct PostgresPostRepository {
    pool: PgPool,
}

impl PostgresPostRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn create_impl(&self, title: &str, content: &str, author_id: i64) -> Result<Post, AppError> {
        let post = sqlx::query_as::<_, Post>(
            r#"
            INSERT INTO posts (title, content, author_id)
            VALUES ($1, $2, $3)
            RETURNING id, title, content, author_id, created_at, updated_at
            "#,
        )
        .bind(title)
        .bind(content)
        .bind(author_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(post)
    }

    async fn find_by_id_impl(&self, id: i64) -> Result<Option<Post>, AppError> {
        let post = sqlx::query_as::<_, Post>(
            "SELECT id, title, content, author_id, created_at, updated_at FROM posts WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(post)
    }

    async fn update_impl(&self, id: i64, title: &str, content: &str) -> Result<Post, AppError> {
        let post = sqlx::query_as::<_, Post>(
            r#"
            UPDATE posts SET title = $1, content = $2, updated_at = NOW()
            WHERE id = $3
            RETURNING id, title, content, author_id, created_at, updated_at
            "#,
        )
        .bind(title)
        .bind(content)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::PostNotFound)?;

        Ok(post)
    }

    async fn delete_impl(&self, id: i64) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM posts WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn list_impl(&self, limit: i64, offset: i64) -> Result<Vec<Post>, AppError> {
        let posts = sqlx::query_as::<_, Post>(
            r#"
            SELECT id, title, content, author_id, created_at, updated_at
            FROM posts
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(posts)
    }

    async fn count_impl(&self) -> Result<i64, AppError> {
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM posts")
            .fetch_one(&self.pool)
            .await?;

        Ok(row.0)
    }
}

#[async_trait]
impl PostRepository for PostgresPostRepository {
    async fn create(&self, title: &str, content: &str, author_id: i64) -> Result<Post, AppError> {
        self.create_impl(title, content, author_id).await
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Post>, AppError> {
        self.find_by_id_impl(id).await
    }

    async fn update(&self, id: i64, title: &str, content: &str) -> Result<Post, AppError> {
        self.update_impl(id, title, content).await
    }

    async fn delete(&self, id: i64) -> Result<bool, AppError> {
        self.delete_impl(id).await
    }

    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Post>, AppError> {
        self.list_impl(limit, offset).await
    }

    async fn count(&self) -> Result<i64, AppError> {
        self.count_impl().await
    }
}
