use datafusion::arrow::array::RecordBatch;
use datafusion::arrow::util::display::array_value_to_string;
use datafusion::common::Result;
use datafusion::prelude::*;

#[derive(Clone, Default, Debug, PartialEq)]
pub struct TableResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone)]
pub struct QueryEngine {
    ctx: SessionContext,
}

impl QueryEngine {
    pub fn new() -> Self {
        Self {
            ctx: SessionContext::new(),
        }
    }

    pub async fn open_csv(&self, table_name: &str, filename: &str) -> Result<()> {
        self.ctx
            .register_csv(table_name, filename, CsvReadOptions::new())
            .await?;
        Ok(())
    }

    pub async fn query(&self, sql: &str) -> Result<Vec<RecordBatch>> {
        self.ctx.sql(sql).await?.collect().await
    }

    pub async fn query_table(&self, sql: &str) -> Result<TableResult> {
        let batches = self.query(sql).await?;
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

    pub fn execute(&self, sql: String) -> std::result::Result<TableResult, String> {
        let runtime = tokio::runtime::Runtime::new().map_err(|error| error.to_string())?;
        runtime
            .block_on(self.query_table(&sql))
            .map_err(|error| error.to_string())
    }

    pub fn open_csv2(&self, table_name: &str, filename: &str) -> std::result::Result<(), String> {
        let runtime = tokio::runtime::Runtime::new().map_err(|error| error.to_string())?;
        runtime
            .block_on(self.open_csv(table_name, filename))
            .map_err(|error| error.to_string())
    }
}
