//! Database tests
//!
//! Ephemeral:   make test-db
//! Production:  make test-production (requires: make up)
//! Interactive: make test-db-interactive

mod common;

use common::TestDb;
use sqlx::Row;

// =============================================================================
// PRODUCTION CONNECTION TEST
// =============================================================================

#[tokio::test]
async fn test_production_connection() {
    use sqlx::postgres::PgPoolOptions;
    use std::time::Duration;

    let db_user = std::env::var("DB_USER").unwrap_or_else(|_| "app_user".to_string());
    let db_pass = std::env::var("DB_PASS").unwrap_or_else(|_| "app_dev_pass".to_string());
    let db_name = std::env::var("DB_NAME").unwrap_or_else(|_| "myapp".to_string());
    let db_host = std::env::var("DB_HOST").unwrap_or_else(|_| "localhost".to_string());
    let db_port = std::env::var("DB_PORT").unwrap_or_else(|_| "5432".to_string());

    let database_url = format!(
        "postgres://{}:{}@{}:{}/{}",
        db_user, db_pass, db_host, db_port, db_name
    );

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await
        .expect("Failed to connect. Is docker-compose up?");

    let result: (i32,) = sqlx::query_as("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("Query failed");
    
    assert_eq!(result.0, 1);
}

// =============================================================================
// EPHEMERAL TESTS (testcontainers)
// =============================================================================

#[tokio::test]
async fn test_db_migrations() {
    let db = TestDb::new().await;

    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables WHERE table_schema = 'public' ORDER BY table_name"
    )
    .fetch_all(&db.pool)
    .await
    .expect("Failed to query tables");

    assert!(tables.contains(&"items".to_string()));
}

#[tokio::test]
async fn test_db_crud() {
    let db = TestDb::new().await;

    // CREATE
    let id: (uuid::Uuid,) = sqlx::query_as(
        "INSERT INTO items (name) VALUES ($1) RETURNING id"
    )
    .bind("Test Item")
    .fetch_one(&db.pool)
    .await
    .expect("INSERT failed");

    // READ
    let row = sqlx::query("SELECT name FROM items WHERE id = $1")
        .bind(id.0)
        .fetch_one(&db.pool)
        .await
        .expect("SELECT failed");
    let name: String = row.get("name");
    assert_eq!(name, "Test Item");

    // UPDATE
    sqlx::query("UPDATE items SET name = $1 WHERE id = $2")
        .bind("Updated Item")
        .bind(id.0)
        .execute(&db.pool)
        .await
        .expect("UPDATE failed");

    // DELETE
    sqlx::query("DELETE FROM items WHERE id = $1")
        .bind(id.0)
        .execute(&db.pool)
        .await
        .expect("DELETE failed");

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM items WHERE id = $1")
        .bind(id.0)
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(count.0, 0);
}

#[tokio::test]
#[ignore]
async fn test_interactive() {
    let db = TestDb::new().await;
    
    // Insert sample data
    sqlx::query("INSERT INTO items (name) VALUES ($1)")
        .bind("Sample Item")
        .execute(&db.pool)
        .await
        .unwrap();

    db.wait_for_inspection(60).await;
}
