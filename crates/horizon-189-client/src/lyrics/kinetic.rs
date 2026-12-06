//! Six different spatial grammars driven by the same absolute word clock.
//! Sampling absolute time makes seeks and dropped frames deterministic.
use super::{View, argb, mix, word_color};
use crate::{sysfont::Weight, ui::Canvas};

pub(super) fn spring(age: f32) -> f32 {
    if age <= 0.0 {
        return 0.0;
    }
    1.0 - (-14.0 * age).exp() * ((19.0 * age).cos() + 14.0 / 19.0 * (19.0 * age).sin())
}

/// Room the animated line takes. Clean (preset 0) wraps: `rows` lines.
pub(super) fn height(view: &View, size: f32, rows: f32) -> f32 {
    match view.options.extras[0] {
        0 => rows * (size + 3.0),
        2 => size * 2.0,
        5 => size * 2.3,
        6 => size * 3.6,
        _ => size * 1.5,
    }
}

/// Word-wrapped rows of `words` at `max` wide: (start index, width) each.
pub(super) fn rows(
    canvas: &Canvas<'_>,
    words: impl Iterator<Item = f32>,
    space: f32,
    max: f32,
) -> Vec<(usize, f32)> {
    let mut out = vec![(0, 0.0f32)];
    for (i, advance) in words.enumerate() {
        let Some(row) = out.last_mut() else { break };
        if row.1 > 0.0 && row.1 + space + advance > max {
            out.push((i, advance));
        } else {
            row.1 += if row.1 > 0.0 { space } else { 0.0 } + advance;
        }
    }
    let _ = canvas;
    out
}

/// Clean: the line wrapped to `max`, still and readable. Each word fills
/// from left to right as it is sung (unsung words sit at 40%), and the
/// rows can centre for the subtitle.
#[allow(clippy::too_many_arguments)]
fn clean(
    canvas: &mut Canvas<'_>,
    view: &View,
    x: f32,
    y: f32,
    size: f32,
    weight: Weight,
    alpha: f32,
    max: f32,
    centred: bool,
) {
    let space = canvas.system_width(" ", size, weight);
    let widths: Vec<f32> = view
        .words
        .iter()
        .map(|w| canvas.system_width(w.text.trim(), size, weight))
        .collect();
    let rows = rows(canvas, widths.iter().copied(), space, max);
    for (r, &(start, width)) in rows.iter().enumerate() {
        let end = rows.get(r + 1).map_or(view.words.len(), |next| next.0);
        let mut cx = if centred { x - width / 2.0 } else { x };
        let cy = y + r as f32 * (size + 3.0);
        for i in start..end {
            let w = &view.words[i];
            let text = w.text.trim();
            let colour = word_color(view.options.color, i, view.words.len(), view.seconds);
            let fill = if view.options.karaoke {
                ((view.lyric_position - w.start) / (w.end - w.start).max(0.04)).clamp(0.0, 1.0)
                    as f32
            } else {
                1.0
            };
            // A soft shadow keeps it readable over bright sky.
            canvas.system_text(
                text,
                cx + 0.6,
                cy + 0.6,
                size,
                weight,
                argb(alpha * 0.45, 0),
            );
            canvas.system_text(text, cx, cy, size, weight, argb(alpha * 0.4, colour));
            if fill > 0.0 {
                let first = canvas.out.len();
                canvas.system_text(text, cx, cy, size, weight, argb(alpha, colour));
                clip_right(canvas, first, cx + widths[i] * fill);
            }
            cx += widths[i] + space;
        }
    }
}

fn clip_right(canvas: &mut Canvas<'_>, first: usize, right: f32) {
    let right = right * canvas.scale + canvas.shift[0];
    for glyph in canvas.out[first..].chunks_mut(6) {
        let lo = glyph
            .iter()
            .map(|v| v.position[0])
            .fold(f32::INFINITY, f32::min);
        let hi = glyph
            .iter()
            .map(|v| v.position[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let u0 = glyph.iter().map(|v| v.uv[0]).fold(f32::INFINITY, f32::min);
        let u1 = glyph
            .iter()
            .map(|v| v.uv[0])
            .fold(f32::NEG_INFINITY, f32::max);
        for v in glyph {
            if v.position[0] > right {
                v.position[0] = right.max(lo);
                v.uv[0] = u0 + (u1 - u0) * ((right - lo) / (hi - lo).max(0.001)).clamp(0.0, 1.0);
                if right <= lo {
                    v.color[3] = 0.0;
                }
            }
        }
    }
}

fn project(canvas: &mut Canvas<'_>, first: usize, y: f32, seconds: f32) {
    let sy = y * canvas.scale + canvas.shift[1];
    let tilt = 0.13 + (seconds * 0.31).sin() * 0.045;
    for v in &mut canvas.out[first..] {
        let dy = v.position[1] - sy;
        let depth = dy * tilt.sin();
        v.position[1] = sy + dy * tilt.cos() * 180.0 / (180.0 + depth);
    }
}

/// The supplied value-box paper, nine-sliced so its rounded, deckled ends
/// keep their shape on a long thin bubble instead of being smeared sideways.
fn paper(canvas: &mut Canvas<'_>, rect: [f32; 4], alpha: f32) {
    // Source pixels of the 2x sprite kept unstretched at each edge.
    const EDGE: f32 = 16.0;
    let (layer, [x, y, w, h]) = crate::art::Image::Poster(8, [360, 252, 144, 64]).place();
    let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
    let slice = crate::art::Slice {
        layer,
        us: [x, x + EDGE, x + w - EDGE, x + w],
        vs: [y, y + EDGE, y + h - EDGE, y + h],
        edges: [EDGE; 4],
    };
    // The sprite is drawn at 2x, so one GUI pixel spans two source pixels.
    canvas.art_slice(slice, rect, 0.5, alpha);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    view: &View,
    x: f32,
    y: f32,
    size: f32,
    weight: Weight,
    alpha: f32,
    max: f32,
    centred: bool,
) -> bool {
    if view.words.is_empty() {
        return false;
    }
    if view.options.extras[0] == 0 {
        clean(canvas, view, x, y, size, weight, alpha, max, centred);
        return true;
    }
    // The older presets keep their own numbering after Clean.
    let preset = view.options.extras[0] - 1;
    let weight = if preset == 5 { Weight::Display } else { weight };
    let reduced = view.options.extras[12] != 0;
    let active = view
        .words
        .iter()
        .rposition(|w| w.start <= view.lyric_position)
        .unwrap_or(0);
    let match_album = view.options.extras[9] != 0;
    let color = |i| {
        if match_album || preset == 4 && view.options.color == 0 {
            view.accent
        } else {
            word_color(view.options.color, i, view.words.len(), view.seconds)
        }
    };
    let secondary = view.art.as_ref().map_or(0xD6D6E0, |a| a.variants.secondary);
    let text_color = if preset == 4 {
        0x1E1E1A
    } else if match_album {
        mix(view.accent, 0xFFFFFF, 0.8)
    } else {
        color(active)
    };
    if preset == 2 {
        // Codestyle reveals characters at the word's own timestamp, with a
        // cursor that follows the actual measured advance (Unicode safe).
        let mut text = String::new();
        for (i, w) in view.words.iter().enumerate() {
            if view.lyric_position < w.start {
                break;
            }
            let t = ((view.lyric_position - w.start) / (w.end - w.start).max(0.04)).clamp(0.0, 1.0);
            let n = if reduced {
                w.text.chars().count()
            } else {
                (w.text.chars().count() as f64 * t).ceil() as usize
            };
            text.extend(w.text.chars().take(n));
            if i == active {
                break;
            }
        }
        let mut row = String::new();
        let mut row_width = 0.0;
        let mut cy = y;
        for c in text.chars() {
            let glyph = c.to_string();
            let advance = canvas.system_width(&glyph, size, Weight::Mono);
            if row_width + advance > 300.0 && !row.is_empty() {
                canvas.system_text(&row, x, cy, size, Weight::Mono, argb(alpha, text_color));
                row.clear();
                row_width = 0.0;
                cy += size + 2.0;
            }
            row.push(c);
            row_width += advance;
        }
        let width = canvas.system_text(&row, x, cy, size, Weight::Mono, argb(alpha, text_color));
        if reduced || (view.seconds * 2.0).fract() < 0.6 {
            canvas.rect(
                x + width + 1.0,
                cy + 1.0,
                x + width + 2.0,
                cy + size,
                argb(alpha, color(active)),
            );
        }
        return true;
    }
    if preset == 1 {
        // A moving three-word lens, with a continuous focal coordinate.
        let a = &view.words[active];
        let t =
            ((view.lyric_position - a.start) / (a.end - a.start).max(0.04)).clamp(0.0, 1.0) as f32;
        let focal = active as f32 + if reduced { 0.0 } else { t - 0.35 };
        let scale_of = |i: usize| {
            let d = i as f32 - focal;
            0.8 + 0.65 * (-d * d * 1.8).exp()
        };
        // The lens passes over the whole line: grow a window of words around
        // the active one while it still fits the card, so the phrase keeps
        // its context instead of collapsing to three floating words.
        let width_of = |canvas: &Canvas<'_>, i: usize| {
            canvas.system_width(&view.words[i].text, size * scale_of(i), weight)
        };
        // The card is sized from the plain line (140..300 wide); stay inside it.
        let room = canvas
            .system_width(&view.current, size, weight)
            .clamp(140.0, 300.0);
        let (mut lo, mut hi) = (active, active);
        let mut used = width_of(canvas, active);
        loop {
            let mut grew = false;
            if hi + 1 < view.words.len() {
                let w = width_of(canvas, hi + 1);
                if used + w <= room {
                    used += w;
                    hi += 1;
                    grew = true;
                }
            }
            if lo > 0 {
                let w = width_of(canvas, lo - 1);
                if used + w <= room {
                    used += w;
                    lo -= 1;
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        let mut cx = x;
        for i in lo..=hi {
            let d = i as f32 - focal;
            let scale = scale_of(i);
            cx += canvas.system_text(
                &view.words[i].text,
                cx,
                y + (1.45 - scale) * size * 0.6,
                size * scale,
                weight,
                argb(
                    alpha * (0.45 + 0.55 * (-d * d).exp()),
                    // Neighbours keep a hint of the cover's second colour,
                    // lifted toward the card's cream: a dark cover colour
                    // was dark on the dark card.
                    if i == active {
                        color(i)
                    } else {
                        mix(secondary, 0xF4E9D6, 0.65)
                    },
                ),
            );
        }
        return true;
    }
    if preset == 5 {
        let centre = x + canvas
            .system_width(&view.current, size, weight)
            .clamp(140.0, 300.0)
            / 2.0;
        for (offset, i) in [
            active.checked_sub(1).map(|i| (-1, i)),
            Some((0, active)),
            (active + 1 < view.words.len()).then_some((1, active + 1)),
        ]
        .into_iter()
        .flatten()
        {
            let w = &view.words[i];
            let age = (view.lyric_position - w.start) as f32;
            let enter = if reduced { 1.0 } else { spring(age) };
            // Neighbours stay readable (at 0.7 em and 30% they were noise).
            let em = if offset == 0 {
                size * (1.3 + 0.2 * enter)
            } else {
                size * 0.88
            };
            let text = w.text.trim();
            let width = canvas.system_width(text, em, weight);
            let px = centre - width / 2.0;
            let py = y
                + size
                + match offset {
                    -1 => -size * 0.95,
                    1 => size * 1.6,
                    _ => 0.0,
                }
                + if offset == 0 {
                    (1.0 - enter) * size * 0.5
                } else {
                    0.0
                };
            canvas.system_text(
                text,
                px,
                py,
                em,
                weight,
                argb(
                    alpha
                        * match offset {
                            0 => 0.6,
                            -1 => 0.45,
                            _ => 0.5,
                        },
                    text_color,
                ),
            );
            if offset == 0 {
                let fill = ((view.lyric_position - w.start) / (w.end - w.start).max(0.04))
                    .clamp(0.0, 1.0) as f32;
                let first = canvas.out.len();
                canvas.system_text(text, px, py, em, weight, argb(alpha, color(i)));
                clip_right(canvas, first, px + width * fill);
                if view.options.extras[11] != 0 {
                    canvas.rect(
                        px - 4.0,
                        py + em * 0.45,
                        px - 2.0,
                        py + em * 0.55,
                        argb(alpha, color(i)),
                    );
                }
            }
        }
        return true;
    }
    let width = canvas.system_width(&view.current, size, weight);
    let line_width = width.min(300.0);
    let origin = if preset == 5 {
        x + (line_width - width).max(0.0) / 2.0
    } else {
        x
    };
    if preset == 4 {
        // Notification arrival uses one shared damped spring, separate from
        // word fill. The backing is the supplied value-box paper sprite.
        let enter = if reduced { 1.0 } else { spring(view.age) };
        if let Some(previous) = view.previous.as_ref() {
            let previous = super::fit(canvas, previous, size * 0.65, Weight::Regular, line_width);
            let width = canvas.system_width(&previous, size * 0.65, Weight::Regular);
            paper(
                canvas,
                [x - 1.0, y - 1.0, x + width + 3.0, y + size * 0.7],
                alpha * 0.55,
            );
            canvas.system_text(
                &previous,
                x + 1.0,
                y,
                size * 0.65,
                Weight::Regular,
                argb(alpha * 0.7, 0x1E1E1A),
            );
        }
        // Rows and widest row from the same word wrap the text uses below,
        // so the paper never runs past the words or the card.
        let (mut rows, mut row, mut widest) = (1.0f32, 0.0f32, 0.0f32);
        for w in &view.words {
            let advance = canvas.system_width(&w.text, size, weight);
            if row > 0.0 && row + advance > 300.0 {
                rows += 1.0;
                row = 0.0;
            }
            row += advance;
            widest = widest.max(row);
        }
        let by = y + size * 0.9 + (1.0 - enter) * size * 1.2;
        paper(
            canvas,
            [
                x - 3.0,
                by - 3.0,
                x + widest + 3.0,
                by + rows * (size + 2.0) + 1.0,
            ],
            alpha * 0.92,
        );
    }
    let mut cx = origin;
    let mut cy = y;
    let mut previous: Option<(f32, f32)> = None;
    for (i, w) in view.words.iter().enumerate() {
        let advance = canvas.system_width(&w.text, size, weight);
        if cx > x && cx + advance > x + 300.0 {
            cx = x;
            cy += size + 2.0;
        }
        let age = (view.lyric_position - w.start) as f32;
        let fill =
            ((view.lyric_position - w.start) / (w.end - w.start).max(0.04)).clamp(0.0, 1.0) as f32;
        let entered = if reduced { 1.0 } else { spring(age) };
        let mut wx = cx;
        let mut wy = cy;
        let mut scale = 1.0;
        let lit = if age >= 0.0 { 1.0 } else { 0.38 };
        match preset {
            0 if !reduced => {
                // Ship: depth arrival, plus perspective plane drift.
                scale = 0.86 + 0.14 * entered;
                wy += (1.0 - entered) * size * 0.75 + (view.seconds * 0.35).sin() * 1.2;
                wx += (view.seconds * 0.28).sin() * 1.5;
            }
            4 => {
                wy +=
                    size * 0.9 + (1.0 - if reduced { 1.0 } else { spring(view.age) }) * size * 1.2;
            }
            5 if !reduced => {
                scale = 0.7 + 0.3 * entered;
                wy += (1.0 - entered) * size;
            }
            _ => {}
        }
        if preset == 3 {
            // Constellation builds a phrase path, one lit node per word.
            let nx = cx + advance * 0.5;
            let ny = cy + size + 3.0 + (i as f32 * 1.7).sin() * 2.0;
            if let Some((px, py)) = previous {
                let steps = ((nx - px).abs() / 2.0).ceil() as u32;
                for j in 0..steps {
                    let t = j as f32 / steps.max(1) as f32;
                    if age < 0.0 || t > entered.clamp(0.0, 1.0) {
                        continue;
                    }
                    let ax = px + (nx - px) * t;
                    let ay = py + (ny - py) * t;
                    canvas.rect(ax, ay, ax + 1.0, ay + 0.5, argb(alpha * 0.45, color(i)));
                }
            }
            canvas.rect(
                nx - 0.8,
                ny - 0.8,
                nx + 0.8,
                ny + 0.8,
                argb(alpha * lit, color(i)),
            );
            previous = Some((nx, ny));
        }
        let first = canvas.out.len();
        canvas.system_text(
            &w.text,
            wx,
            wy,
            size * scale,
            weight,
            argb(
                alpha * if preset == 4 { 0.5 } else { lit * 0.65 },
                text_color,
            ),
        );
        if preset == 0 && !reduced {
            project(canvas, first, wy, view.seconds);
        }
        if view.options.karaoke && fill > 0.0 {
            let first = canvas.out.len();
            // On the cream bubble the sung part is full-strength ink; a pale
            // album accent there was cream on cream.
            let ink = if preset == 4 { text_color } else { color(i) };
            canvas.system_text(&w.text, wx, wy, size * scale, weight, argb(alpha, ink));
            clip_right(canvas, first, wx + advance * scale * fill);
            if preset == 0 && !reduced {
                project(canvas, first, wy, view.seconds);
            }
        }
        if preset == 5 && view.options.extras[11] != 0 && i == active {
            canvas.rect(
                wx - 2.0,
                wy + size * 0.45,
                wx - 1.0,
                wy + size * 0.55,
                argb(alpha, color(i)),
            );
        }
        cx += advance;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spring_has_no_prearrival_jump_and_settles() {
        assert_eq!(spring(-0.2), 0.0);
        assert_eq!(spring(0.0), 0.0);
        assert!((spring(1.0) - 1.0).abs() < 0.00001);
        assert!(spring(0.15) > 0.9);
    }
}
