use beamterm_renderer::{CellData, FontAtlasData, FontStyle, GlyphEffect, SelectionMode, Terminal};

static ATLAS_BYTES: &[u8] = include_bytes!("../bitmap_font.atlas");

fn str_to_cells<'a>(s: &'a str) -> Vec<CellData<'a>> {
    let mut cells = Vec::with_capacity(s.chars().count());
    let mut it = s.char_indices().peekable();

    while let Some((start, _ch)) = it.next() {
        let end = it.peek().map(|(i, _)| *i).unwrap_or(s.len());
        let slice = &s[start..end]; // &str subslice into `s` (zero-copy)
        cells.push(CellData::new(
            slice,
            FontStyle::Normal,
            GlyphEffect::None,
            0xffffff,
            0x000000,
        ));
    }

    cells
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create terminal with default font atlas
    let mut terminal = Terminal::builder("#canvas")
        .default_mouse_input_handler(SelectionMode::Linear, true)
        .fallback_glyph("@")
        .font_atlas(FontAtlasData::from_binary(ATLAS_BYTES).unwrap())
        .build()?;

    // Handle window resize
    let (new_width, new_height) = (12 * 5, 21 * 6);
    terminal.resize(new_width, new_height).unwrap();

    // あ

    // let s = format!("{:?}", terminal.cell_size());
    // let cells = str_to_cells(&s);
    let cells = str_to_cells("|aａ || 😀 ||ああ ||🙂<-||あ  ||ｶ😀  |");
    terminal.update_cells(cells.into_iter())?;
    terminal.render_frame()?;

    Ok(())
}
