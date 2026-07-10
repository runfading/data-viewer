use crate::{card, muted};
use data::{QueryEngine, TableResult};
use windows_reactor::{
    button, hstack, text_block, text_box, vstack, Element, ElementExt, HookRef, MutationTrigger,
    RenderCx,
};

pub fn query_panel(
    cx: &mut RenderCx,
    run_query: MutationTrigger<TableResult>,
    is_loading: bool,
    engine_ref: HookRef<QueryEngine>,
) -> Element {
    let (sql, set_sql) = cx.use_state("SELECT * FROM \"dataset_1\" LIMIT 200;".to_string());

    let engine = engine_ref.get_cloned();

    let sql_for_query = sql.clone();
    let execute_query = move || {
        let engine = engine.clone();
        let sql = sql_for_query.clone();
        run_query.fire(move || engine.execute(sql));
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
