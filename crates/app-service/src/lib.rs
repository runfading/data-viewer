use app_types::TableResult;

pub type ServiceResult<T> = Result<T, String>;

/// Business operations exposed to the UI independently of the data engine.
pub trait DataService: Send + Sync {
    fn open_dataset(&self, table_name: String, filename: String) -> ServiceResult<()>;

    fn execute_sql(&self, sql: String) -> ServiceResult<TableResult>;
}
