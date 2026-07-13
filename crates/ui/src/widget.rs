use windows_reactor::{border, text_block, Element, ElementExt, ThemeRef, Thickness};

pub fn card(content: impl Into<Element>) -> Element {
    border(content)
        .background(ThemeRef::CardBackground)
        .border_brush(ThemeRef::CardStroke)
        .border_thickness(Thickness::uniform(1.0))
        .corner_radius(8.0)
        .padding(Thickness::uniform(16.0))
        .into()
}

pub fn muted(value: impl Into<String>) -> Element {
    text_block(value)
        .font_size(13.0)
        .foreground(ThemeRef::SecondaryText)
        .into()
}

pub fn table_cell(value: impl Into<String>, width: f64, bold: bool) -> Element {
    let value = text_block(value).width(width);
    let value = if bold { value.bold() } else { value };

    border(value)
        .width(width)
        .padding(Thickness::xy(12.0, 9.0))
        .border_brush(ThemeRef::DividerStroke)
        .border_thickness(Thickness::uniform(1.0))
        .into()
}
