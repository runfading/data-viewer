use app_service::{DataService, ServiceResult};
use app_types::TableResult;
use std::sync::Arc;
use windows_reactor::*;

struct MockDataService;

impl DataService for MockDataService {
    fn open_dataset(&self, _table_name: String, _filename: String) -> ServiceResult<()> {
        Ok(())
    }

    fn execute_sql(&self, _sql: String) -> ServiceResult<TableResult> {
        Ok(TableResult {
            columns: vec!["name".into(), "price".into(), "date".into()],
            rows: vec![
                vec!["Apple".into(), "12.50".into(), "2026-07-12".into()],
                vec!["Orange".into(), "8.00".into(), "2026-07-12".into()],
                vec!["Pear".into(), "10.25".into(), "2026-07-11".into()],
            ],
        })
    }
}

fn main() -> Result<()> {
    bootstrap()?;

    let service: Arc<dyn DataService> = Arc::new(MockDataService);

    App::new()
        .title("DataViewer UI Preview")
        .inner_size(1240.0, 800.0)
        .render(move |cx| ui::app(cx, service.clone()))
}
