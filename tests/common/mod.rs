use sqlx::{PgPool, postgres::PgPoolOptions};
use testcontainers::{ContainerAsync, runners::AsyncRunner};
use testcontainers_modules::postgres::Postgres;
use std::time::Duration;

/// Ephemeral PostgreSQL for testing
pub struct TestDb {
    pub pool: PgPool,
    pub host: String,
    pub port: u16,
    _container: ContainerAsync<Postgres>,
}

impl TestDb {
    pub async fn new() -> Self {
        let container = Postgres::default()
            .start()
            .await
            .expect("Failed to start postgres container");

        let host = container.get_host().await.expect("Failed to get host");
        let port = container.get_host_port_ipv4(5432).await.expect("Failed to get port");

        let database_url = format!("postgres://postgres:postgres@{}:{}/postgres", host, port);

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(30))
            .connect(&database_url)
            .await
            .expect("Failed to connect");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("Failed to run migrations");

        Self {
            pool,
            host: host.to_string(),
            port,
            _container: container,
        }
    }

    pub fn psql_command(&self) -> String {
        format!("psql postgres://postgres:postgres@{}:{}/postgres", self.host, self.port)
    }

    pub async fn wait_for_inspection(&self, seconds: u64) {
        println!("\n  Container up for {} seconds", seconds);
        println!("  Connect: {}\n", self.psql_command());
        tokio::time::sleep(tokio::time::Duration::from_secs(seconds)).await;
    }
}
