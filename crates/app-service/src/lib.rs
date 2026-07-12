use app_types::TableResult;

pub type ServiceResult<T> = Result<T, String>;

pub trait DataService: Send + Sync {
    fn open_csv(&self, table_name: String, filename: String) -> ServiceResult<()>;

    fn execute_sql(&self, sql: String) -> ServiceResult<TableResult>;
}
