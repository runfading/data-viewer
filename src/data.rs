use datafusion::arrow::array::RecordBatch;
use datafusion::common::Result;
use datafusion::prelude::*;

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
        let df = self.ctx.sql(sql).await?;

        let result = df.collect().await?;

        Ok(result)
    }
}
