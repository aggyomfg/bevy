use crate::ExtractedGlyph;
use bevy_asset::AssetId;
use bevy_color::LinearRgba;
use bevy_image::Image;
use bevy_math::Rect;
use bevy_text::PositionedGlyph;

pub(super) struct GlyphBatch {
    pub image: AssetId<Image>,
    pub glyphs: Vec<ExtractedGlyph>,
}

impl GlyphBatch {
    pub(super) fn extract(
        glyphs: &[PositionedGlyph],
        viewport: Option<Rect>,
        same_section: impl Fn(&PositionedGlyph, &PositionedGlyph) -> bool,
        mut color: impl FnMut(&PositionedGlyph) -> LinearRgba,
    ) -> impl Iterator<Item = Self> {
        glyphs
            .chunk_by(move |a, b| {
                a.atlas_info.texture == b.atlas_info.texture && same_section(a, b)
            })
            .filter_map(move |run| {
                let image = run.first()?.atlas_info.texture;
                let visible = run.iter().filter(|glyph| {
                    viewport.is_none_or(|bounds| {
                        let rect =
                            Rect::from_center_size(glyph.position, glyph.atlas_info.rect.size());
                        !bounds.intersect(rect).is_empty()
                    })
                });
                // Size the allocation to the visible run, even for a full document in one atlas.
                let count = if viewport.is_some() {
                    visible.clone().count()
                } else {
                    run.len()
                };
                if count == 0 {
                    return None;
                }
                let mut glyphs = Vec::with_capacity(count);
                glyphs.extend(visible.map(|glyph| ExtractedGlyph {
                    color: color(glyph),
                    translation: glyph.position,
                    rect: glyph.atlas_info.rect,
                }));
                Some(Self { image, glyphs })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::Vec2;
    use bevy_text::GlyphAtlasInfo;

    fn glyph(x: f32, section_index: u32, texture: AssetId<Image>) -> PositionedGlyph {
        PositionedGlyph {
            position: Vec2::new(x, 5.0),
            atlas_info: GlyphAtlasInfo {
                texture,
                rect: Rect::from_corners(Vec2::ZERO, Vec2::splat(4.0)),
                offset: Vec2::ZERO,
                is_alpha_mask: true,
            },
            section_index,
            line_index: 0,
        }
    }

    #[test]
    fn clips_partial_glyphs_conservatively_and_skips_empty_atlas_runs() {
        let a = AssetId::default();
        let b = AssetId::Uuid {
            uuid: Default::default(),
        };
        let layout = [
            glyph(-20.0, 0, a),
            glyph(9.0, 1, b),
            glyph(15.0, 2, b),
            glyph(21.0, 3, a),
            glyph(30.0, 4, a),
        ];
        let mut sections = Vec::new();
        let batches: Vec<_> = GlyphBatch::extract(
            &layout,
            Some(Rect::new(10.0, 0.0, 20.0, 10.0)),
            |_, _| true,
            |g| {
                sections.push(g.section_index);
                LinearRgba::WHITE
            },
        )
        .collect();
        assert_eq!(sections, [1, 2, 3]);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].image, b);
        assert_eq!(batches[0].glyphs.len(), 2);
        assert_eq!(batches[1].image, a);
        assert_eq!(batches[1].glyphs[0].translation.x, 21.0);
    }

    #[test]
    fn unclipped_shadows_keep_section_boundaries() {
        let image = AssetId::default();
        let layout = [
            glyph(-10.0, 0, image),
            glyph(5.0, 1, image),
            glyph(25.0, 1, image),
        ];
        let sizes: Vec<_> = GlyphBatch::extract(
            &layout,
            None,
            |a, b| a.section_index == b.section_index,
            |_| LinearRgba::WHITE,
        )
        .map(|batch| batch.glyphs.len())
        .collect();
        assert_eq!(sizes, [1, 2]);
    }
}
