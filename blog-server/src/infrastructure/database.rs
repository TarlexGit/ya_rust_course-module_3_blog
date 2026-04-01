use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::time::{sleep, Duration};
use tracing::{info, warn};

const MAX_CONNECTIONS: u32 = 5;
const CONNECT_RETRIES: usize = 20;
const RETRY_DELAY_MS: u64 = 1500;

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let mut last_err: Option<sqlx::Error> = None;

    for attempt in 1..=CONNECT_RETRIES {
        match PgPoolOptions::new()
            .max_connections(MAX_CONNECTIONS)
            .connect(database_url)
            .await
        {
            Ok(pool) => {
                info!("Database connection established on attempt {}", attempt);
                return Ok(pool);
            }
            Err(err) => {
                warn!(
                    "Database connection attempt {}/{} failed: {}",
                    attempt, CONNECT_RETRIES, err
                );
                last_err = Some(err);
                sleep(Duration::from_millis(RETRY_DELAY_MS)).await;
            }
        }
    }

    Err(last_err.expect("connection error must be present"))
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}
