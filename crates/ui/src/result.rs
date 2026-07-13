use crate::widget::{card, muted, table_cell};
use app_types::TableResult;
use windows_reactor::{
    hstack, scroll_view, text_block, vstack, Element,
    ElementExt, MutationState, ScrollViewContentOrientation, ThemeRef,
};

pub fn result_panel(state: &MutationState<TableResult>) -> Element {
    match state {
        MutationState::Idle => result_message(
            "查询结果",
            "执行 SQL 后将在这里显示结果。",
            ThemeRef::SecondaryText,
        ),
        MutationState::Loading => {
            result_message("查询结果", "正在执行查询...", ThemeRef::SecondaryText)
        }
        MutationState::Error(error) => result_message("查询失败", error, ThemeRef::SystemCritical),
        MutationState::Success(result) => table_result(result),
    }
}

fn result_message(title: &str, message: &str, color: ThemeRef) -> Element {
    card(
        vstack((
            text_block(title).font_size(20.0).bold(),
            text_block(message).font_size(13.0).foreground(color),
        ))
        .spacing(6.0),
    )
}

fn table_result(result: &TableResult) -> Element {
    let width = 160.0;
    let header = hstack(
        result
            .columns
            .iter()
            .cloned()
            .map(|value| table_cell(value, width, true))
            .collect::<Vec<_>>(),
    );
    let rows = result
        .rows
        .iter()
        .map(|row| {
            hstack(
                row.iter()
                    .cloned()
                    .map(|value| table_cell(value, width, false))
                    .collect::<Vec<_>>(),
            )
            .into()
        })
        .collect::<Vec<Element>>();

    card(
        vstack((
            text_block("查询结果").font_size(20.0).bold(),
            muted(format!(
                "{} 行，{} 列",
                result.rows.len(),
                result.columns.len()
            )),
            scroll_view(vstack((Element::from(header), Element::from(vstack(rows)))))
                .height(440.0)
                .content_orientation(ScrollViewContentOrientation::Both),
        ))
        .spacing(6.0),
    )
}
