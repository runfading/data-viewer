use app_service::{DataService, ServiceResult};
use app_types::TableResult;
use datafusion::arrow::array::RecordBatch;
use datafusion::arrow::util::display::array_value_to_string;
use datafusion::common::Result as DataFusionResult;
use datafusion::prelude::*;
use tokio::runtime::{Builder, Runtime};

pub struct DataFusionService {
    context: SessionContext,
    runtime: Runtime,
}

impl DataFusionService {
    pub fn new() -> ServiceResult<Self> {
        let runtime = Builder::new_multi_thread()
            .enable_all()
            .thread_name("data-viewer-worker")
            .build()
            .map_err(|error| error.to_string())?;

        Ok(Self {
            context: SessionContext::new(),
            runtime,
        })
    }

    async fn register_dataset(
        context: SessionContext,
        table_name: String,
        filename: String,
    ) -> DataFusionResult<()> {
        let extension = std::path::Path::new(&filename)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();

        match extension.as_str() {
            "csv" => {
                context
                    .register_csv(&table_name, &filename, CsvReadOptions::new())
                    .await?;
            }
            "tsv" => {
                context
                    .register_csv(
                        &table_name,
                        &filename,
                        CsvReadOptions::new().delimiter(b'\t'),
                    )
                    .await?;
            }
            "parquet" => {
                context
                    .register_parquet(&table_name, &filename, ParquetReadOptions::default())
                    .await?;
            }
            "json" | "jsonl" | "ndjson" => {
                context
                    .register_json(&table_name, &filename, JsonReadOptions::default())
                    .await?;
            }
            _ => {
                return Err(datafusion::error::DataFusionError::Plan(format!(
                    "unsupported data file: {filename}"
                )));
            }
        }

        Ok(())
    }

    async fn query(context: SessionContext, sql: String) -> DataFusionResult<Vec<RecordBatch>> {
        context.sql(&sql).await?.collect().await
    }

    async fn query_table(context: SessionContext, sql: String) -> DataFusionResult<TableResult> {
        let batches = Self::query(context, sql).await?;
        let columns = batches
            .first()
            .map(|batch| {
                batch
                    .schema()
                    .fields()
                    .iter()
                    .map(|field| field.name().to_string())
                    .collect()
            })
            .unwrap_or_default();

        let mut rows = Vec::new();
        for batch in batches {
            for row_index in 0..batch.num_rows() {
                let row = batch
                    .columns()
                    .iter()
                    .map(|column| array_value_to_string(column.as_ref(), row_index))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                rows.push(row);
            }
        }

        Ok(TableResult { columns, rows })
    }
}

impl DataService for DataFusionService {
    fn open_dataset(&self, table_name: String, filename: String) -> ServiceResult<()> {
        self.runtime
            .block_on(Self::register_dataset(
                self.context.clone(),
                table_name,
                filename,
            ))
            .map_err(|error| error.to_string())
    }

    fn execute_sql(&self, sql: String) -> ServiceResult<TableResult> {
        self.runtime
            .block_on(Self::query_table(self.context.clone(), sql))
            .map_err(|error| error.to_string())
    }
}
