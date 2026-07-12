use crate::{card, muted};
use app_service::DataService;
use std::sync::Arc;
use windows_reactor::{
    border, button, set_requested_theme, text_block, vstack, ComboBox, Element, ElementExt, RenderCx,
    RequestedTheme, ThemeRef, Thickness,
};

pub fn dataset_panel(cx: &mut RenderCx, service: Arc<dyn DataService>) -> Element {
    let (dataset_state, open_dataset) = cx.use_mutation::<()>();

    card(
        vstack((
            text_block("数据集").font_size(20.0).bold(),
            muted("读取 CSV / Parquet 后，可直接用 SQL 查询。"),
            button("打开文件")
                .enabled(!dataset_state.is_loading())
                .on_click(move || {
                    let service = service.clone();
                    open_dataset.fire(move || {
                        service.open_csv(
                            "pricing_record".to_string(),
                            "D:\\code\\bevy-project\\data-viewer\\pricing_record.csv".to_string(),
                        )
                    });
                })
                .accent(),
            file_summary(),
            appearance(cx),
            formats(),
        ))
        .spacing(16.0),
    )
}

/// 说明
fn file_summary() -> Element {
    border(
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
    .padding(Thickness::uniform(16.0))
    .into()
}

/// 支持的格式说明
fn formats() -> Element {
    border(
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
    .padding(Thickness::uniform(16.0))
    .into()
}

/// 外观菜单
fn appearance(cx: &mut RenderCx) -> Element {
    let (theme_index, set_theme_index) = cx.use_state(0_i32);

    let on_theme_changed = move |index| {
        set_theme_index.call(index);
        set_requested_theme(match index {
            1 => RequestedTheme::Light,
            2 => RequestedTheme::Dark,
            _ => RequestedTheme::Default,
        });
    };

    border(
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
    .padding(Thickness::uniform(16.0))
    .into()
}
