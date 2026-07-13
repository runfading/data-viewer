use crate::file_picker::pick_data_file;
use crate::widget::{card, muted};
use app_service::DataService;
use std::path::Path;
use std::sync::Arc;
use windows_reactor::{
    ComboBox, Element, ElementExt, MutationState, RenderCx, RequestedTheme, ThemeRef, Thickness,
    border, button, set_requested_theme, text_block, vstack,
};

#[derive(Clone, Debug, Default, PartialEq)]
struct LoadedDataset {
    filename: String,
    table_name: String,
}

pub fn dataset_panel(cx: &mut RenderCx, service: Arc<dyn DataService>) -> Element {
    let (dataset_state, open_dataset) = cx.use_mutation::<LoadedDataset>();

    card(
        vstack((
            text_block("数据集").font_size(20.0).bold(),
            muted("选择 CSV、TSV、Parquet 或 JSON Lines 文件后，可直接使用 SQL 查询。"),
            button("打开文件")
                .enabled(!dataset_state.is_loading())
                .on_click(move || match pick_data_file() {
                    Ok(Some(filename)) => {
                        let service = service.clone();
                        match table_name_from_filename(&filename) {
                            Ok(table_name) => {
                                let loaded = LoadedDataset {
                                    filename: filename.clone(),
                                    table_name: table_name.clone(),
                                };
                                open_dataset.fire(move || {
                                    service.open_dataset(table_name, filename)?;
                                    Ok(loaded)
                                });
                            }
                            Err(error) => open_dataset.fire(move || Err(error)),
                        }
                    }
                    Ok(None) => {}
                    Err(error) => open_dataset.fire(move || Err(error)),
                })
                .accent(),
            file_summary(&dataset_state),
            appearance(cx),
            formats(),
        ))
        .spacing(16.0),
    )
}

fn table_name_from_filename(filename: &str) -> Result<String, String> {
    Path::new(filename)
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("无法从文件名生成表名: {filename}"))
}

fn file_summary(state: &MutationState<LoadedDataset>) -> Element {
    let content = match state {
        MutationState::Idle => vstack((
            text_block("尚未打开文件").bold(),
            muted("SQL 表名将使用文件名（不含扩展名）"),
        )),
        MutationState::Loading => vstack((
            text_block("正在加载文件...").bold(),
            muted("完成后可使用文件名查询"),
        )),
        MutationState::Error(error) => vstack((
            text_block("文件加载失败").bold(),
            text_block(error)
                .font_size(13.0)
                .foreground(ThemeRef::SystemCritical),
        )),
        MutationState::Success(dataset) => {
            let path = Path::new(&dataset.filename);
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or(&dataset.filename);
            let format = path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("未知")
                .to_ascii_uppercase();

            vstack((
                text_block(name).bold(),
                muted(format!("格式: {format}")),
                muted(format!("SQL 表名: {}", dataset.table_name)),
            ))
        }
    };

    border(content.spacing(8.0))
        .border_brush(ThemeRef::ControlStrokeSecondary)
        .border_thickness(Thickness::uniform(1.0))
        .corner_radius(7.0)
        .padding(Thickness::uniform(16.0))
        .into()
}

fn formats() -> Element {
    border(
        vstack((
            text_block("支持格式").bold(),
            muted(".csv  逗号分隔文本"),
            muted(".tsv  制表符分隔文本"),
            muted(".parquet  Parquet 列式数据"),
            muted(".json / .jsonl / .ndjson  JSON Lines 数据"),
        ))
        .spacing(8.0),
    )
    .border_brush(ThemeRef::ControlStrokeSecondary)
    .border_thickness(Thickness::uniform(1.0))
    .corner_radius(7.0)
    .padding(Thickness::uniform(16.0))
    .into()
}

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
