use diesel_async::{
    pooled_connection::{bb8::Pool, AsyncDieselConnectionManager},
    AsyncPgConnection,
};
pub mod models;
pub mod queries;

mod schema;

pub type PgPool = Pool<AsyncPgConnection>;

pub async fn create_pool(
    database_url: &str,
    max_connections: u32,
) -> Result<PgPool, Box<dyn std::error::Error + Send + Sync>> {
    let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url);

    Ok(PgPool::builder()
        .max_size(max_connections)
        .build(manager)
        .await?)
}
