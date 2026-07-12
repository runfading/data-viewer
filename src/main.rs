use app_service::DataService;
use data::DataFusionService;
use std::sync::Arc;
use ui::app;
use windows_reactor::*;

fn main() -> Result<()> {
    bootstrap()?;
    let service: Arc<dyn DataService> =
        Arc::new(DataFusionService::new().expect("failed to initialize the data service"));

    App::new()
        .title("DataViewer 本地数据读取与 SQL 查询原型")
        .inner_size(1240.0, 800.0)
        .render(move |cx| app(cx, service.clone()))
}
