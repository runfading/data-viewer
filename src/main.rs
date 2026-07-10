mod ui;
mod data;

use crate::ui::app;
use windows_reactor::*;
use crate::data::QueryEngine;

fn main() -> Result<()> {
    bootstrap()?;
    App::new()
        .title("DataViewer 本地数据读取与 SQL 查询原型")
        .inner_size(1240.0, 800.0)
        .render(app)
}
