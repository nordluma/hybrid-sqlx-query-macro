use anyhow::{Context, Error};
use sqlx::{Execute, Row, SqlitePool, sqlite::SqliteRow};

use crate::{check_query, database::SqliteQueryFromRowExt};

#[derive(Debug, sqlx::FromRow)]
pub struct UserCore<T> {
    id: String,
    name: String,
    #[sqlx(flatten)]
    fields: T,
}

#[derive(Debug, sqlx::FromRow)]
pub struct Full {
    city: String,
    country: String,
    phone_number: String,
}

pub async fn get_full_user(db_pool: &SqlitePool, id: &str) -> Result<UserCore<Full>, Error> {
    check_query!("SELECT * FROM users WHERE id = ?1", id)
        .fetch_one_as(db_pool)
        .await
        .context("failed to get full user from database")
}

#[derive(Debug)]
pub struct Contact {
    phone_number: String,
}

impl sqlx::FromRow<'_, SqliteRow> for Contact {
    fn from_row(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        let phone_number: String = row.try_get("phone_number")?;
        if phone_number.len() > 1 {
            return Err(sqlx::Error::ColumnDecode {
                index: "phone_number".to_owned(),
                source: anyhow::anyhow!("invalid phone_number: {phone_number}")
                    .into_boxed_dyn_error(),
            });
        }

        Ok(Contact { phone_number })
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct Location {
    city: String,
    country: String,
}

pub async fn get_user_location(
    db_pool: &SqlitePool,
    id: &str,
) -> Result<UserCore<Location>, Error> {
    check_query!(
        "SELECT id, name, city, country 
        FROM users 
        WHERE id = ?1",
        id
    )
    .fetch_one_as(db_pool)
    .await
    .context("failed to get user with location data")
}

pub async fn get_user_contact(db_pool: &SqlitePool, id: &str) -> Result<UserCore<Contact>, Error> {
    check_query!("SELECT id, name, phone_number FROM users WHERE id = ?", id)
        .fetch_one_as(db_pool)
        .await
        .context("failed to get user with contact data")
}
