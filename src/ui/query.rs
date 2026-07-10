use crate::ui::{card, muted};
use windows_reactor::{
    button, hstack, text_block, text_box, vstack, Element, ElementExt, SetState,
};

pub fn query_panel(sql:String,set_sql: SetState<String>) -> Element {
    card(
        vstack((
            hstack((
                text_block("SQL 查询").font_size(20.0).bold(),
                button("重置查询").subtle(),
                button("执行查询").accent(),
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
