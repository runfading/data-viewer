use crate::ui::{card, muted};
use windows_reactor::{
    border, hstack, scroll_view, text_block, vstack, Element, ElementExt,
    ScrollViewContentOrientation, ThemeRef, Thickness,
};

pub fn result_panel() -> Element {
    let header = hstack((
        table_cell("id", 110.0, true),
        table_cell("name", 190.0, true),
        table_cell("age", 130.0, true),
        table_cell("score", 170.0, true),
        table_cell("active", 150.0, true),
    ));

    let rows: Vec<Element> = (1..=30)
        .map(|id| {
            hstack((
                table_cell(id.to_string(), 110.0, false),
                table_cell(format!("user_{id}"), 190.0, false),
                table_cell((20 + id).to_string(), 130.0, false),
                table_cell(format!("{:.2}", 60.0 + id as f64 * 0.37), 170.0, false),
                table_cell(if id % 2 == 0 { "True" } else { "False" }, 150.0, false),
            ))
            .into()
        })
        .collect();

    card(
        vstack((
            text_block("查询结果").font_size(20.0).bold(),
            muted("100 行，5 列"),
            scroll_view(vstack((Element::from(header), Element::from(vstack(rows)))))
                .height(440.0)
                .content_orientation(ScrollViewContentOrientation::Both),
        ))
        .spacing(6.0),
    )
}

fn table_cell(value: impl Into<String>, width: f64, bold: bool) -> Element {
    let value = text_block(value).width(width);
    let value = if bold { value.bold() } else { value };

    border(value)
        .width(width)
        .padding(Thickness::xy(12.0, 9.0))
        .border_brush(ThemeRef::DividerStroke)
        .border_thickness(Thickness::uniform(1.0))
        .into()
}
