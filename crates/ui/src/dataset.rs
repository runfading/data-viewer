use crate::{card, muted};
use data::QueryEngine;
use windows_reactor::{
    border, button, text_block, vstack, ComboBox, Element, ElementExt, HookRef, IntoCallback,
    ThemeRef, Thickness,
};

pub fn dataset_panel(
    query_state: HookRef<QueryEngine>,
    theme_index: i32,
    on_theme_changed: impl IntoCallback<i32>,
) -> Element {
    let file_summary = border(
        vstack((
            text_block("sample.parquet").bold(),
            muted("格式: PARQUET"),
            muted("SQL 别名: dataset_1"),
            muted("列数: 5"),
            muted("预览上限: 200 行"),
        ))
        .spacing(8.0),
    )
    .border_brush(ThemeRef::ControlStrokeSecondary)
    .border_thickness(Thickness::uniform(1.0))
    .corner_radius(7.0)
    .padding(Thickness::uniform(16.0));

    let appearance = border(
        vstack((
            text_block("外观").bold(),
            ComboBox::new(["跟随系统", "浅色", "深色"])
                .selected_index(theme_index)
                .on_selection_changed(on_theme_changed),
        ))
        .spacing(10.0),
    )
    .border_brush(ThemeRef::ControlStrokeSecondary)
    .border_thickness(Thickness::uniform(1.0))
    .corner_radius(7.0)
    .padding(Thickness::uniform(16.0));

    let formats = border(
        vstack((
            text_block("支持格式").bold(),
            muted(".csv  使用 read_csv_auto 自动识别"),
            muted(".tsv  使用制表符分隔读取"),
            muted(".parquet  使用 read_parquet 读取列式数据"),
            muted(".json / .jsonl / .ndjson  使用 read_json_auto"),
            muted("后续格式可通过 DataSetReader 扩展。"),
        ))
        .spacing(8.0),
    )
    .border_brush(ThemeRef::ControlStrokeSecondary)
    .border_thickness(Thickness::uniform(1.0))
    .corner_radius(7.0)
    .padding(Thickness::uniform(16.0));

    card(
        vstack((
            text_block("数据集").font_size(20.0).bold(),
            muted("读取 CSV / Parquet 后，可直接用 SQL 查询。"),
            button("打开文件")
                .on_click(move || open_file(&query_state.borrow()))
                .accent(),
            Element::from(file_summary),
            Element::from(appearance),
            Element::from(formats),
        ))
        .spacing(16.0),
    )
}

fn open_file(query_engine: &QueryEngine) {
    query_engine
        .open_csv2(
            "pricing_record",
            "D:\\code\\bevy-project\\data-viewer\\pricing_record.csv",
        )
        .unwrap();
}
