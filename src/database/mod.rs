mod checked_query;
mod user;

pub use checked_query::*;
pub use user::*;

use futures::future::BoxFuture;
use sqlx::{
    Error, FromRow, Row, Sqlite, SqlitePool,
    query::{Map, Query},
    sqlite::{SqliteArguments, SqliteRow},
};

/// Extra methods for query! results so they can use your `FromRow` type.
pub trait SqliteQueryFromRowExt<'q, 'c>
where
    'q: 'c,
{
    fn fetch_all_as<T>(self, pool: &'c SqlitePool) -> BoxFuture<'c, Result<Vec<T>, Error>>
    where
        T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin + 'static;

    fn fetch_one_as<T>(self, pool: &'c SqlitePool) -> BoxFuture<'c, Result<T, Error>>
    where
        T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin + 'static;

    fn fetch_optional_as<T>(self, pool: &'c SqlitePool) -> BoxFuture<'c, Result<Option<T>, Error>>
    where
        T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin + 'static;
}

impl<'q, 'c> SqliteQueryFromRowExt<'q, 'c> for Query<'q, Sqlite, SqliteArguments<'q>>
where
    'q: 'c,
{
    fn fetch_all_as<T>(self, pool: &'c SqlitePool) -> BoxFuture<'c, Result<Vec<T>, Error>>
    where
        T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin + 'static,
    {
        Box::pin(async move {
            let rows = self.fetch_all(pool).await?;
            rows.into_iter().map(|r| T::from_row(&r)).collect()
        })
    }

    fn fetch_one_as<T>(self, pool: &'c SqlitePool) -> BoxFuture<'c, Result<T, Error>>
    where
        T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin + 'static,
    {
        Box::pin(async move {
            let r = self.fetch_one(pool).await?;
            T::from_row(&r)
        })
    }

    fn fetch_optional_as<T>(self, pool: &'c SqlitePool) -> BoxFuture<'c, Result<Option<T>, Error>>
    where
        T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin + 'static,
    {
        Box::pin(async move {
            let opt = self.fetch_optional(pool).await?;
            opt.map(|r| T::from_row(&r)).transpose()
        })
    }
}
