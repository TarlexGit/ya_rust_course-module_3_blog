use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::{window, console};

const DEFAULT_SERVER_URL: &str = "http://localhost:8080";
const TOKEN_KEY: &str = "blog_token";
const USER_KEY: &str = "blog_user";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuthResponse {
    token: String,
    user: UserInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UserInfo {
    id: i64,
    username: String,
    email: String,
    created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PostData {
    id: i64,
    title: String,
    content: String,
    author_id: i64,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ListPostsResponse {
    posts: Vec<PostData>,
    total: i64,
    limit: i64,
    offset: i64,
}

#[wasm_bindgen]
pub struct BlogApp {
    server_url: String,
    token: Option<String>,
}

#[wasm_bindgen]
impl BlogApp {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let token = get_token_from_storage();
        console::log_1(&JsValue::from_str("[blog-wasm] BlogApp::new"));
        Self {
            server_url: DEFAULT_SERVER_URL.to_string(),
            token,
        }
    }

    #[wasm_bindgen]
    pub fn is_authenticated(&self) -> bool {
        self.token.is_some()
    }

    #[wasm_bindgen]
    pub fn get_current_user(&self) -> JsValue {
        get_user_from_storage()
            .map(|u| serde_wasm_bindgen::to_value(&u).unwrap_or(JsValue::NULL))
            .unwrap_or(JsValue::NULL)
    }

    #[wasm_bindgen]
    pub fn logout(&mut self) {
        self.token = None;
        remove_from_storage(TOKEN_KEY);
        remove_from_storage(USER_KEY);
    }

    #[wasm_bindgen]
    pub async fn register(
        &mut self,
        username: String,
        email: String,
        password: String,
    ) -> Result<JsValue, JsValue> {
        console::log_1(&JsValue::from_str("[blog-wasm] register request"));
        let body = serde_json::json!({
            "username": username,
            "email": email,
            "password": password,
        });

        let resp = Request::post(&format!("{}/api/auth/register", self.server_url))
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .map_err(|e| JsValue::from_str(&e.to_string()))?
            .send()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        if !resp.ok() {
            let text = resp.text().await.unwrap_or_default();
            return Err(JsValue::from_str(&format!("Registration failed: {}", text)));
        }

        let auth: AuthResponse = resp
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        self.token = Some(auth.token.clone());
        save_token_to_storage(&auth.token);
        save_user_to_storage(&auth.user);

        serde_wasm_bindgen::to_value(&auth).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub async fn login(
        &mut self,
        username: String,
        password: String,
    ) -> Result<JsValue, JsValue> {
        console::log_1(&JsValue::from_str("[blog-wasm] login request"));
        let body = serde_json::json!({
            "username": username,
            "password": password,
        });

        let resp = Request::post(&format!("{}/api/auth/login", self.server_url))
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .map_err(|e| JsValue::from_str(&e.to_string()))?
            .send()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        if !resp.ok() {
            let text = resp.text().await.unwrap_or_default();
            return Err(JsValue::from_str(&format!("Login failed: {}", text)));
        }

        let auth: AuthResponse = resp
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        self.token = Some(auth.token.clone());
        save_token_to_storage(&auth.token);
        save_user_to_storage(&auth.user);

        serde_wasm_bindgen::to_value(&auth).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub async fn load_posts(&self) -> Result<JsValue, JsValue> {
        console::log_1(&JsValue::from_str("[blog-wasm] load_posts request"));
        let resp = Request::get(&format!("{}/api/posts?limit=50&offset=0", self.server_url))
            .send()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        if !resp.ok() {
            let text = resp.text().await.unwrap_or_default();
            return Err(JsValue::from_str(&format!("Failed to load posts: {}", text)));
        }

        let list: ListPostsResponse = resp
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        serde_wasm_bindgen::to_value(&list).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub async fn create_post(
        &self,
        title: String,
        content: String,
    ) -> Result<JsValue, JsValue> {
        console::log_1(&JsValue::from_str("[blog-wasm] create_post request"));
        let token = self
            .token
            .as_ref()
            .ok_or_else(|| JsValue::from_str("Not authenticated"))?;

        let body = serde_json::json!({
            "title": title,
            "content": content,
        });

        let resp = Request::post(&format!("{}/api/posts", self.server_url))
            .header("Content-Type", "application/json")
            .header("Authorization", &format!("Bearer {}", token))
            .body(body.to_string())
            .map_err(|e| JsValue::from_str(&e.to_string()))?
            .send()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        if !resp.ok() {
            let text = resp.text().await.unwrap_or_default();
            return Err(JsValue::from_str(&format!("Failed to create post: {}", text)));
        }

        let post: PostData = resp
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        serde_wasm_bindgen::to_value(&post).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub async fn update_post(
        &self,
        id: i64,
        title: String,
        content: String,
    ) -> Result<JsValue, JsValue> {
        console::log_1(&JsValue::from_str("[blog-wasm] update_post request"));
        let token = self
            .token
            .as_ref()
            .ok_or_else(|| JsValue::from_str("Not authenticated"))?;

        let body = serde_json::json!({
            "title": title,
            "content": content,
        });

        let resp = Request::put(&format!("{}/api/posts/{}", self.server_url, id))
            .header("Content-Type", "application/json")
            .header("Authorization", &format!("Bearer {}", token))
            .body(body.to_string())
            .map_err(|e| JsValue::from_str(&e.to_string()))?
            .send()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        if !resp.ok() {
            let text = resp.text().await.unwrap_or_default();
            return Err(JsValue::from_str(&format!("Failed to update post: {}", text)));
        }

        let post: PostData = resp
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        serde_wasm_bindgen::to_value(&post).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub async fn delete_post(&self, id: i64) -> Result<(), JsValue> {
        console::log_1(&JsValue::from_str(&format!("[blog-wasm] delete_post request id={}", id)));
        let token = self
            .token
            .as_ref()
            .ok_or_else(|| JsValue::from_str("Not authenticated"))?;

        let resp = Request::delete(&format!("{}/api/posts/{}", self.server_url, id))
            .header("Authorization", &format!("Bearer {}", token))
            .send()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        if !resp.ok() {
            let text = resp.text().await.unwrap_or_default();
            return Err(JsValue::from_str(&format!("Failed to delete post: {}", text)));
        }

        Ok(())
    }
}

fn get_storage() -> Option<web_sys::Storage> {
    window()?.local_storage().ok()?
}

fn save_token_to_storage(token: &str) {
    if let Some(storage) = get_storage() {
        let _ = storage.set_item(TOKEN_KEY, token);
    }
}

fn get_token_from_storage() -> Option<String> {
    get_storage()?.get_item(TOKEN_KEY).ok()?
}

fn save_user_to_storage(user: &UserInfo) {
    if let Some(storage) = get_storage() {
        if let Ok(json) = serde_json::to_string(user) {
            let _ = storage.set_item(USER_KEY, &json);
        }
    }
}

fn get_user_from_storage() -> Option<UserInfo> {
    let storage = get_storage()?;
    let json = storage.get_item(USER_KEY).ok()??;
    serde_json::from_str(&json).ok()
}

fn remove_from_storage(key: &str) {
    if let Some(storage) = get_storage() {
        let _ = storage.remove_item(key);
    }
}
