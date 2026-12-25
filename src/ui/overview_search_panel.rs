use pangocairo::cairo::{self, ImageSurface};
use pangocairo::pango::FontDescription;
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::gles::{GlesRenderer, GlesTexture};
use smithay::output::Output;
use smithay::reexports::gbm::Format as Fourcc;
use smithay::utils::{Logical, Point, Size, Transform};

use crate::render_helpers::primary_gpu_texture::PrimaryGpuTextureRenderElement;
use crate::render_helpers::renderer::NiriRenderer;
use crate::render_helpers::texture::{TextureBuffer, TextureRenderElement};
use crate::utils::{output_size, to_physical_precise_round};

const FONT: &str = "sans 14px";
const PADDING: f64 = 12.;
pub const MAX_ROWS: usize = 12;
const MIN_WIDTH: f64 = 480.;

pub fn render<R: NiriRenderer>(
    renderer: &mut R,
    output: &Output,
    query: &str,
    entries: &[String],
    selected: Option<usize>,
) -> anyhow::Result<PrimaryGpuTextureRenderElement> {
    let scale = output.current_scale().fractional_scale();
    let (buffer, size) =
        render_buffer(renderer.as_gles_renderer(), scale, query, entries, selected)?;

    let out = output_size(output).to_f64();
    let location: Point<f64, Logical> = Point::from((
        ((out.w - size.w) / 2.).max(0.),
        ((out.h - size.h) / 2.).max(0.),
    ));
    let location = location.to_physical_precise_round(scale).to_logical(scale);

    let elem = TextureRenderElement::from_texture_buffer(
        buffer,
        location,
        1.,
        None,
        None,
        Kind::Unspecified,
    );
    Ok(PrimaryGpuTextureRenderElement(elem))
}

fn visible_rows(entries: &[String], selected: Option<usize>) -> (usize, &[String]) {
    let start = selected.map_or(0, |s| (s + 1).saturating_sub(MAX_ROWS));
    let start = start.min(entries.len());
    let end = (start + MAX_ROWS).min(entries.len());
    (start, &entries[start..end])
}

fn render_buffer(
    renderer: &mut GlesRenderer,
    scale: f64,
    query: &str,
    entries: &[String],
    selected: Option<usize>,
) -> anyhow::Result<(TextureBuffer<GlesTexture>, Size<f64, Logical>)> {
    let padding: i32 = to_physical_precise_round(scale, PADDING);
    let mut font = FontDescription::from_string(FONT);
    font.set_absolute_size(to_physical_precise_round::<f64>(scale, font.size()));

    let (start, rows) = visible_rows(entries, selected);
    let highlighted_line = selected
        .and_then(|s| s.checked_sub(start))
        .filter(|row| *row < rows.len())
        .map(|row| row + 1);

    let mut lines = vec![format!("› {query}")];
    lines.extend(rows.iter().cloned());

    let probe = ImageSurface::create(cairo::Format::ARgb32, 0, 0)?;
    let probe_cr = cairo::Context::new(&probe)?;
    let layout = pangocairo::functions::create_layout(&probe_cr);
    layout.set_font_description(Some(&font));

    let mut text_width: i32 = 0;
    let mut line_height: i32 = 0;
    for line in &lines {
        layout.set_text(line);
        let (w, h) = layout.pixel_size();
        text_width = text_width.max(w);
        line_height = line_height.max(h);
    }

    let min_width: i32 = to_physical_precise_round(scale, MIN_WIDTH);
    let width = (text_width + 2 * padding).max(min_width);
    let height = line_height * lines.len() as i32 + 2 * padding;

    let surface = ImageSurface::create(cairo::Format::ARgb32, width, height)?;
    let cr = cairo::Context::new(&surface)?;
    cr.set_source_rgb(0.1, 0.1, 0.1);
    cr.paint()?;

    let layout = pangocairo::functions::create_layout(&cr);
    layout.set_font_description(Some(&font));

    for (i, line) in lines.iter().enumerate() {
        let y = padding + line_height * i as i32;
        if highlighted_line == Some(i) {
            cr.set_source_rgb(0.25, 0.35, 0.55);
            cr.rectangle(0., y.into(), width.into(), line_height.into());
            cr.fill()?;
        }
        cr.set_source_rgb(1., 1., 1.);
        cr.move_to(padding.into(), y.into());
        layout.set_text(line);
        pangocairo::functions::show_layout(&cr, &layout);
    }
    drop(cr);

    let data = surface.take_data()?;
    let buffer = TextureBuffer::from_memory(
        renderer,
        &data,
        Fourcc::Argb8888,
        (width, height),
        false,
        scale,
        Transform::Normal,
        Vec::new(),
    )?;
    let size = Size::from((f64::from(width) / scale, f64::from(height) / scale));
    Ok((buffer, size))
}
