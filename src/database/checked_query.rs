use sqlx::{
    Sqlite,
    query::Query,
    sqlite::{SqliteArguments, SqliteRow},
};

use crate::database::SqliteQueryFromRowExt;

#[macro_export]
macro_rules! check_query {
    ($sql:literal) => {{
        // Compile-time check
        let checked_query = sqlx::query!($sql).sql();

        $crate::database::CheckedQuery::new(sqlx::query(checked_query))
    }};
    ($sql:literal, $($param:expr),+ $(,)?) => {{
        // Compile-time check with parameters
        let checked_query = sqlx::query!($sql, $($param),+).sql();

        let query = sqlx::query(checked_query)
        $(.bind($param))+;

        $crate::database::CheckedQuery::new(query)
    }};
}

pub struct CheckedQuery<'q> {
    query: Query<'q, Sqlite, SqliteArguments<'q>>,
}

impl<'q, 'c> SqliteQueryFromRowExt<'q, 'c> for CheckedQuery<'q>
where
    'q: 'c,
{
    fn fetch_all_as<T>(
        self,
        pool: &'c sqlx::SqlitePool,
    ) -> futures::future::BoxFuture<'c, Result<Vec<T>, sqlx::Error>>
    where
        T: for<'r> sqlx::FromRow<'r, sqlx::sqlite::SqliteRow> + Send + Unpin + 'static,
    {
        Box::pin(async move {
            let rows: Vec<SqliteRow> = self.query.fetch_all(pool).await?;
            rows.into_iter().map(|r| T::from_row(&r)).collect()
        })
    }

    fn fetch_one_as<T>(
        self,
        pool: &'c sqlx::SqlitePool,
    ) -> futures::future::BoxFuture<'c, Result<T, sqlx::Error>>
    where
        T: for<'r> sqlx::FromRow<'r, sqlx::sqlite::SqliteRow> + Send + Unpin + 'static,
    {
        Box::pin(async move {
            self.query
                .fetch_one(pool)
                .await
                .and_then(|r| T::from_row(&r))
        })
    }

    fn fetch_optional_as<T>(
        self,
        pool: &'c sqlx::SqlitePool,
    ) -> futures::future::BoxFuture<'c, Result<Option<T>, sqlx::Error>>
    where
        T: for<'r> sqlx::FromRow<'r, sqlx::sqlite::SqliteRow> + Send + Unpin + 'static,
    {
        Box::pin(async move {
            let opt: Option<SqliteRow> = self.query.fetch_optional(pool).await?;

            opt.map(|r| T::from_row(&r)).transpose()
        })
    }
}

impl<'q> CheckedQuery<'q> {
    pub fn new(query: Query<'q, Sqlite, SqliteArguments<'q>>) -> Self {
        Self { query }
    }
}
