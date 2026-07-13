use crate::widget::{card, muted};
use app_service::DataService;
use app_types::TableResult;
use std::sync::Arc;
use windows_reactor::{
    Element, ElementExt, MutationTrigger, RenderCx, button, hstack, text_block, text_box, vstack,
};

pub fn query_panel(
    cx: &mut RenderCx,
    run_query: MutationTrigger<TableResult>,
    is_loading: bool,
    service: Arc<dyn DataService>,
) -> Element {
    let (sql, set_sql) = cx.use_state("".to_string());

    let sql_for_query = sql.clone();
    let execute_query = move || {
        let service = service.clone();
        let sql = sql_for_query.clone();
        run_query.fire(move || service.execute_sql(sql));
    };

    card(
        vstack((
            hstack((
                text_block("SQL 查询").font_size(20.0).bold(),
                button("重置查询").subtle(),
                button("执行查询")
                    .accent()
                    .enabled(!is_loading)
                    .on_click(execute_query),
            ))
            .spacing(10.0),
            muted("查询当前加载的数据集视图，默认限制 200 行。"),
            text_box(sql)
                .multiline()
                .height(108.0)
                .on_text_changed(move |value: String| set_sql.call(value)),
        ))
        .spacing(8.0),
    )
}
