use crate::model::{
    Entity, FinancialAccount, FinancialEvent, FinancialTransaction,
};
use std::marker::PhantomData;
use uuid::Uuid;

pub struct EntityRepository<R, T> {
    repo: R,
    _marker: PhantomData<T>,
}

impl<R, T> EntityRepository<R, T>
where
    R: crate::db::core::Repository<
        Row = ::sqlx::sqlite::SqliteRow,
        Error = ::sqlx::Error,
    >,
    T: Entity
        + for<'r> ::sqlx::FromRow<'r, ::sqlx::sqlite::SqliteRow>
        + Send
        + Unpin,
{
    pub fn new(repo: R) -> Self {
        Self {
            repo,
            _marker: PhantomData,
        }
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<T, ::sqlx::Error> {
        let sql = format!(
            "SELECT * FROM {} WHERE {} = ?",
            T::table_name(),
            T::primary_key_name()
        );
        let row = self
            .repo
            .query_row(&sql, vec![crate::db::core::Arg::Uuid(id)])
            .await?;

        T::from_row(&row)
    }

    #[allow(dead_code)]
    pub async fn get_all(&self) -> Result<Vec<T>, ::sqlx::Error> {
        let sql = format!("SELECT * FROM {}", T::table_name());
        let rows = self.repo.query_all(&sql, vec![]).await?;
        rows.into_iter().map(|r| T::from_row(&r)).collect()
    }

    #[allow(dead_code)]
    pub async fn delete_by_id(&self, id: Uuid) -> Result<u64, ::sqlx::Error> {
        let sql = format!(
            "DELETE FROM {} WHERE {} = ?",
            T::table_name(),
            T::primary_key_name()
        );
        self.repo
            .execute(&sql, vec![crate::db::core::Arg::Uuid(id)])
            .await
    }
}

pub struct FinancialAccountRepository<R> {
    base: EntityRepository<R, FinancialAccount>,
}

impl<R> FinancialAccountRepository<R>
where
    R: crate::db::core::Repository<
        Row = ::sqlx::sqlite::SqliteRow,
        Error = ::sqlx::Error,
    >,
{
    pub fn new(repo: R) -> Self {
        Self {
            base: EntityRepository::new(repo),
        }
    }

    pub async fn get_by_id(
        &self,
        id: &str,
    ) -> Result<FinancialAccount, ::sqlx::Error> {
        let uuid_val =
            Uuid::parse_str(id).map_err(|_| ::sqlx::Error::RowNotFound)?;
        self.base.get_by_id(uuid_val).await
    }
}

pub struct FinancialEventRepository<R> {
    base: EntityRepository<R, FinancialEvent>,
}

impl<R> FinancialEventRepository<R>
where
    R: crate::db::core::Repository<
        Row = ::sqlx::sqlite::SqliteRow,
        Error = ::sqlx::Error,
    >,
{
    pub fn new(repo: R) -> Self {
        Self {
            base: EntityRepository::new(repo),
        }
    }

    pub async fn get_by_id(
        &self,
        id: &str,
    ) -> Result<FinancialEvent, ::sqlx::Error> {
        let uuid_val =
            Uuid::parse_str(id).map_err(|_| ::sqlx::Error::RowNotFound)?;
        self.base.get_by_id(uuid_val).await
    }
}

pub struct FinancialTransactionRepository<R> {
    base: EntityRepository<R, FinancialTransaction>,
}

impl<R> FinancialTransactionRepository<R>
where
    R: crate::db::core::Repository<
        Row = ::sqlx::sqlite::SqliteRow,
        Error = ::sqlx::Error,
    >,
{
    pub fn new(repo: R) -> Self {
        Self {
            base: EntityRepository::new(repo),
        }
    }

    pub async fn get_by_id(
        &self,
        id: &str,
    ) -> Result<FinancialTransaction, ::sqlx::Error> {
        let uuid_val =
            Uuid::parse_str(id).map_err(|_| ::sqlx::Error::RowNotFound)?;
        self.base.get_by_id(uuid_val).await
    }
}
