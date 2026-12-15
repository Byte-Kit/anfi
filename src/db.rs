pub mod core {
    use uuid::Uuid;

    pub enum Arg {
        Boolean(bool),
        Floating64(f64),
        Integer32(i32),
        Integer64(i64),
        String(String),
        Uuid(Uuid),
        Null,
    }

    pub trait Repository {
        type Row;
        type Error;

        async fn query_row(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<Self::Row, Self::Error>;
        async fn query_optional(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<Option<Self::Row>, Self::Error>;
        async fn query_all(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<Vec<Self::Row>, Self::Error>;
        async fn execute(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<u64, Self::Error>;
    }
}

pub mod sqlx {
    use super::core::{Arg, Repository};
    use ::sqlx::{
        Arguments, AssertSqlSafe, Error, query_with,
        sqlite::{SqliteArguments, SqlitePool, SqliteRow},
    };

    fn build_sqlite_args(args: Vec<Arg>) -> SqliteArguments {
        let mut sqlite_args = SqliteArguments::default();
        for arg in args {
            let _ = match arg {
                Arg::String(arg_value) => sqlite_args.add(arg_value),
                Arg::Integer32(arg_value) => sqlite_args.add(arg_value),
                Arg::Floating64(arg_value) => sqlite_args.add(arg_value),
                Arg::Boolean(arg_value) => sqlite_args.add(arg_value),
                Arg::Integer64(arg_value) => sqlite_args.add(arg_value),
                Arg::Uuid(arg_value) => sqlite_args.add(arg_value),
                Arg::Null => sqlite_args.add(None::<String>),
            };
        }
        sqlite_args
    }

    pub struct SqliteRepository {
        pool: SqlitePool,
    }

    impl SqliteRepository {
        pub fn new(pool: SqlitePool) -> Self {
            Self { pool }
        }
    }

    impl Repository for SqliteRepository {
        type Row = SqliteRow;
        type Error = Error;

        async fn query_row(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<Self::Row, Self::Error> {
            query_with(AssertSqlSafe(sql), build_sqlite_args(args))
                .fetch_one(&self.pool)
                .await
        }

        async fn query_optional(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<Option<Self::Row>, Self::Error> {
            query_with(AssertSqlSafe(sql), build_sqlite_args(args))
                .fetch_optional(&self.pool)
                .await
        }

        async fn query_all(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<Vec<Self::Row>, Self::Error> {
            query_with(AssertSqlSafe(sql), build_sqlite_args(args))
                .fetch_all(&self.pool)
                .await
        }

        async fn execute(
            &self,
            sql: &str,
            args: Vec<Arg>,
        ) -> Result<u64, Self::Error> {
            let result =
                query_with(AssertSqlSafe(sql), build_sqlite_args(args))
                    .execute(&self.pool)
                    .await?;
            Ok(result.rows_affected())
        }
    }
}
