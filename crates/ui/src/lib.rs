mod dataset;
mod file_picker;
mod query;
mod result;

use crate::dataset::dataset_panel;
use crate::query::query_panel;
use crate::result::result_panel;
use app_service::DataService;
use app_types::TableResult;
use std::sync::Arc;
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

pub fn app(cx: &mut RenderCx, service: Arc<dyn DataService>) -> Element {
    let (query_state, run_query) = cx.use_mutation::<TableResult>();

    let content = grid((
        dataset_panel(cx, service.clone()).grid_column(0),
        grid((
            query_panel(cx, run_query, query_state.is_loading(), service).grid_row(0),
            result_panel(&query_state).grid_row(1),
        ))
        .rows([GridLength::Star(1.0), GridLength::Star(2.0)])
        .grid_column(1),
    ))
    .columns([GridLength::Star(1.0), GridLength::Star(3.0)])
    .column_spacing(16.0)
    .background(ThemeRef::SolidBackground);

    content.into()
}
