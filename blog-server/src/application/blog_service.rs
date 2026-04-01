use std::sync::Arc;

use async_trait::async_trait;
use tracing::{info, warn};

use crate::domain::error::AppError;
use crate::domain::post::Post;

#[async_trait]
pub trait PostRepository: Send + Sync {
    async fn create(&self, title: &str, content: &str, author_id: i64) -> Result<Post, AppError>;
    async fn find_by_id(&self, id: i64) -> Result<Option<Post>, AppError>;
    async fn update(&self, id: i64, title: &str, content: &str) -> Result<Post, AppError>;
    async fn delete(&self, id: i64) -> Result<bool, AppError>;
    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Post>, AppError>;
    async fn count(&self) -> Result<i64, AppError>;
}

pub struct BlogService {
    post_repo: Arc<dyn PostRepository>,
}

impl BlogService {
    pub fn new(post_repo: Arc<dyn PostRepository>) -> Self {
        Self { post_repo }
    }

    pub async fn create_post(
        &self,
        title: &str,
        content: &str,
        author_id: i64,
    ) -> Result<Post, AppError> {
        let post = self.post_repo.create(title, content, author_id).await?;
        info!(post_id = post.id, author_id, "Post created");
        Ok(post)
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, AppError> {
        self.post_repo
            .find_by_id(id)
            .await?
            .ok_or(AppError::PostNotFound)
    }

    pub async fn update_post(
        &self,
        id: i64,
        title: &str,
        content: &str,
        user_id: i64,
    ) -> Result<Post, AppError> {
        let post = self.get_post(id).await?;
        if post.author_id != user_id {
            warn!(
                post_id = id,
                post_author_id = post.author_id,
                requester_user_id = user_id,
                "Forbidden update attempt"
            );
            return Err(AppError::Forbidden);
        }
        let updated = self.post_repo.update(id, title, content).await?;
        info!(post_id = id, "Post updated");
        Ok(updated)
    }

    pub async fn delete_post(&self, id: i64, user_id: i64) -> Result<(), AppError> {
        let post = self.get_post(id).await?;
        if post.author_id != user_id {
            warn!(
                post_id = id,
                post_author_id = post.author_id,
                requester_user_id = user_id,
                "Forbidden delete attempt"
            );
            return Err(AppError::Forbidden);
        }
        self.post_repo.delete(id).await?;
        info!(post_id = id, "Post deleted");
        Ok(())
    }

    pub async fn list_posts(&self, limit: i64, offset: i64) -> Result<(Vec<Post>, i64), AppError> {
        let posts = self.post_repo.list(limit, offset).await?;
        let total = self.post_repo.count().await?;
        Ok((posts, total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tokio::sync::Mutex;

    struct MockPostRepository {
        posts: Mutex<HashMap<i64, Post>>,
        next_id: Mutex<i64>,
    }

    impl MockPostRepository {
        fn new() -> Self {
            Self {
                posts: Mutex::new(HashMap::new()),
                next_id: Mutex::new(1),
            }
        }
    }

    #[async_trait]
    impl PostRepository for MockPostRepository {
        async fn create(&self, title: &str, content: &str, author_id: i64) -> Result<Post, AppError> {
            let mut next_id = self.next_id.lock().await;
            let post = Post {
                id: *next_id,
                title: title.to_string(),
                content: content.to_string(),
                author_id,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };
            *next_id += 1;
            self.posts.lock().await.insert(post.id, post.clone());
            Ok(post)
        }

        async fn find_by_id(&self, id: i64) -> Result<Option<Post>, AppError> {
            Ok(self.posts.lock().await.get(&id).cloned())
        }

        async fn update(&self, id: i64, title: &str, content: &str) -> Result<Post, AppError> {
            let mut posts = self.posts.lock().await;
            let post = posts.get_mut(&id).ok_or(AppError::PostNotFound)?;
            post.title = title.to_string();
            post.content = content.to_string();
            post.updated_at = chrono::Utc::now();
            Ok(post.clone())
        }

        async fn delete(&self, id: i64) -> Result<bool, AppError> {
            Ok(self.posts.lock().await.remove(&id).is_some())
        }

        async fn list(&self, _limit: i64, _offset: i64) -> Result<Vec<Post>, AppError> {
            Ok(self.posts.lock().await.values().cloned().collect())
        }

        async fn count(&self) -> Result<i64, AppError> {
            Ok(self.posts.lock().await.len() as i64)
        }
    }

    #[tokio::test]
    async fn create_and_get_post_success() {
        let repo: Arc<dyn PostRepository> = Arc::new(MockPostRepository::new());
        let service = BlogService::new(repo);

        let created = service
            .create_post("title", "content", 7)
            .await
            .expect("create must succeed");
        let fetched = service.get_post(created.id).await.expect("get must succeed");

        assert_eq!(fetched.author_id, 7);
        assert_eq!(fetched.title, "title");
    }

    #[tokio::test]
    async fn update_post_forbidden_for_non_author() {
        let repo: Arc<dyn PostRepository> = Arc::new(MockPostRepository::new());
        let service = BlogService::new(repo);

        let created = service
            .create_post("title", "content", 100)
            .await
            .expect("create must succeed");

        let err = service
            .update_post(created.id, "new", "new content", 200)
            .await
            .err()
            .expect("must fail");

        assert!(matches!(err, AppError::Forbidden));
    }

    #[tokio::test]
    async fn delete_post_forbidden_for_non_author() {
        let repo: Arc<dyn PostRepository> = Arc::new(MockPostRepository::new());
        let service = BlogService::new(repo);

        let created = service
            .create_post("title", "content", 100)
            .await
            .expect("create must succeed");

        let err = service
            .delete_post(created.id, 999)
            .await
            .err()
            .expect("must fail");

        assert!(matches!(err, AppError::Forbidden));
    }
}
