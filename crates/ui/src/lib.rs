mod dataset;
mod query;
mod result;

use crate::dataset::dataset_panel;
use crate::query::query_panel;
use crate::result::result_panel;
use windows_reactor::*;

fn card(content: impl Into<Element>) -> Element {
    border(content)
        .background(ThemeRef::CardBackground)
        .border_brush(ThemeRef::CardStroke)
        .border_thickness(Thickness::uniform(1.0))
        .corner_radius(8.0)
        .padding(Thickness::uniform(16.0))
        .into()
}

fn muted(value: impl Into<String>) -> Element {
    text_block(value)
        .font_size(13.0)
        .foreground(ThemeRef::SecondaryText)
        .into()
}

pub fn app(cx: &mut RenderCx) -> Element {
    let (sql, set_sql) = cx.use_state("SELECT * FROM \"dataset_1\" LIMIT 200;".to_string());
    let (theme_index, set_theme_index) = cx.use_state(0_i32);

    let content = grid((
        // 数据集
        dataset_panel(theme_index, move |index| {
            set_theme_index.call(index);
            set_requested_theme(match index {
                1 => RequestedTheme::Light,
                2 => RequestedTheme::Dark,
                _ => RequestedTheme::Default,
            });
        })
            .grid_column(0),
        // 查询和结果页
        grid((
            query_panel(sql, set_sql).grid_row(0),
            result_panel().grid_row(1),
        ))
            .rows([GridLength::Star(1.0), GridLength::Star(2.0)])
            .grid_column(1),
    ))
        .columns([GridLength::Star(1.0), GridLength::Star(3.0)])
        .column_spacing(16.0)
        .background(ThemeRef::SolidBackground)
        .padding(Thickness::uniform(16.0));

    content.into()
}
