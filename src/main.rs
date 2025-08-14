#![allow(unused)]

use sqlx::{
    SqlitePool,
    query::Map,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::database::{SqliteQueryFromRowExt, get_full_user, get_user_contact, get_user_location};

mod database;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_pool = get_db_pool().await?;
    let user_id = create_user(&db_pool).await?;
    let full_user = get_full_user(&db_pool, &user_id).await?;
    println!("{full_user:?}");

    let user_location = get_user_location(&db_pool, &user_id).await?;
    println!("{user_location:?}");

    let user_contact = get_user_contact(&db_pool, &user_id).await?;
    println!("{user_contact:?}");

    Ok(())
}

async fn get_db_pool() -> Result<SqlitePool, sqlx::Error> {
    let opts = SqliteConnectOptions::new().filename("test.db");
    SqlitePoolOptions::default().connect_with(opts).await
}

async fn create_user(db_pool: &SqlitePool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar!(
        "INSERT INTO users (
            id, name, city, country,  phone_number
        ) VALUES (?1, ?2, ?3, ?4, ?5) 
        RETURNING id",
        "one",
        "test_user",
        "helsinki",
        "finland",
        "040123456"
    )
    .fetch_one(db_pool)
    .await
}
