use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;
use std::path::Path;

use image::imageops::FilterType;
use image::{ImageFormat, RgbaImage};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};

use crate::error::{GenError, GenResult};
use crate::render::RenderedFile;

pub const ICON_DIR: &str = "assets/app-icon";
const MIN_PIXELS: u32 = 512;
const HICOLOR_PIXELS: [u32; 9] = [16, 22, 24, 32, 48, 64, 128, 256, 512];
const ICO_PIXELS: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];
const ICNS_ENTRIES: [(&[u8; 4], u32); 9] = [
    (b"icp4", 16),
    (b"ic11", 32),
    (b"icp5", 32),
    (b"ic12", 64),
    (b"ic07", 128),
    (b"ic08", 256),
    (b"ic09", 512),
    (b"ic14", 512),
    (b"ic10", 1024),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Png,
    Svg,
}

impl Kind {
    fn of(path: &Path) -> GenResult<Self> {
        let extension = path.extension().and_then(|extension| extension.to_str());
        match extension.map(str::to_ascii_lowercase).as_deref() {
            Some("png") => Ok(Self::Png),
            Some("svg") => Ok(Self::Svg),
            _ => Err(GenError::usage(format!(
                "icon must be a .png or .svg file: {}",
                path.display()
            ))),
        }
    }

    fn source_path(self) -> &'static str {
        match self {
            Self::Png => "assets/app-icon/source.png",
            Self::Svg => "assets/app-icon/source.svg",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppIcon {
    kind: Kind,
    bytes: Vec<u8>,
}

enum Artwork {
    Raster(RgbaImage),
    Vector(Box<Tree>),
}

struct Drawing<'a> {
    image: Cow<'a, RgbaImage>,
    png: Vec<u8>,
}

type Drawings<'a> = BTreeMap<u32, Drawing<'a>>;

impl AppIcon {
    pub fn load(path: &Path) -> GenResult<Self> {
        let kind = Kind::of(path)?;
        let bytes = std::fs::read(path)
            .map_err(|error| GenError::usage(format!("read icon {}: {error}", path.display())))?;
        let icon = Self { kind, bytes };
        icon.artwork()?;
        Ok(icon)
    }

    pub fn source_path(&self) -> &'static str {
        self.kind.source_path()
    }

    fn artwork(&self) -> GenResult<Artwork> {
        match self.kind {
            Kind::Png => {
                let image = image::load_from_memory_with_format(&self.bytes, ImageFormat::Png)
                    .map_err(|error| GenError::usage(format!("read icon: {error}")))?
                    .into_rgba8();
                let (width, height) = image.dimensions();
                if width != height || width < MIN_PIXELS {
                    return Err(GenError::usage(format!(
                        "icon must be square and at least {MIN_PIXELS} pixels wide; this one is {width}x{height}"
                    )));
                }
                Ok(Artwork::Raster(image))
            }
            Kind::Svg => {
                let tree = Tree::from_data(&self.bytes, &Options::default())
                    .map_err(|error| GenError::usage(format!("read icon: {error}")))?;
                let size = tree.size();
                if size.width() != size.height() {
                    return Err(GenError::usage(format!(
                        "icon must be square; this one is {}x{}",
                        size.width(),
                        size.height()
                    )));
                }
                Ok(Artwork::Vector(Box::new(tree)))
            }
        }
    }

    pub fn files(&self, crate_name: &str) -> GenResult<Vec<RenderedFile>> {
        let artwork = self.artwork()?;
        let drawings = artwork.drawings()?;
        let mut files = vec![
            (self.source_path().to_string(), self.bytes.clone()),
            (format!("{ICON_DIR}/{crate_name}.icns"), icns(&drawings)),
            (format!("{ICON_DIR}/{crate_name}.ico"), ico(&drawings)),
        ];
        for pixels in HICOLOR_PIXELS {
            files.push((
                format!("{ICON_DIR}/hicolor/{pixels}x{pixels}/apps/{crate_name}.png"),
                drawings[&pixels].png.clone(),
            ));
        }
        if self.kind == Kind::Svg {
            files.push((
                format!("{ICON_DIR}/hicolor/scalable/apps/{crate_name}.svg"),
                self.bytes.clone(),
            ));
        }
        Ok(files
            .into_iter()
            .map(|(path, bytes)| RenderedFile {
                path,
                owner: "generated".to_string(),
                bytes,
            })
            .collect())
    }
}

impl Artwork {
    fn drawings(&self) -> GenResult<Drawings<'_>> {
        let sizes: BTreeSet<u32> = HICOLOR_PIXELS
            .into_iter()
            .chain(ICO_PIXELS)
            .chain(ICNS_ENTRIES.into_iter().map(|(_, pixels)| pixels))
            .filter(|&pixels| self.can_fill(pixels))
            .collect();
        sizes
            .into_iter()
            .map(|pixels| {
                let image = self.at(pixels)?;
                let png = png(&image)?;
                Ok((pixels, Drawing { image, png }))
            })
            .collect()
    }

    fn at(&self, pixels: u32) -> GenResult<Cow<'_, RgbaImage>> {
        match self {
            Self::Raster(image) if image.width() == pixels => Ok(Cow::Borrowed(image)),
            Self::Raster(image) => Ok(Cow::Owned(image::imageops::resize(
                image,
                pixels,
                pixels,
                FilterType::Lanczos3,
            ))),
            Self::Vector(tree) => {
                let failed = || GenError::io(format!("draw icon at {pixels} pixels"));
                let mut pixmap = Pixmap::new(pixels, pixels).ok_or_else(failed)?;
                let scale = pixels as f32 / tree.size().width();
                resvg::render(
                    tree,
                    Transform::from_scale(scale, scale),
                    &mut pixmap.as_mut(),
                );
                let rgba = pixmap
                    .pixels()
                    .iter()
                    .flat_map(|pixel| {
                        let color = pixel.demultiply();
                        [color.red(), color.green(), color.blue(), color.alpha()]
                    })
                    .collect();
                RgbaImage::from_raw(pixels, pixels, rgba)
                    .map(Cow::Owned)
                    .ok_or_else(failed)
            }
        }
    }

    fn can_fill(&self, pixels: u32) -> bool {
        match self {
            Self::Raster(image) => image.width() >= pixels,
            Self::Vector(_) => true,
        }
    }
}

fn png(image: &RgbaImage) -> GenResult<Vec<u8>> {
    let mut out = Cursor::new(Vec::new());
    image
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|error| GenError::io(format!("write icon: {error}")))?;
    Ok(out.into_inner())
}

fn icns(drawings: &Drawings) -> Vec<u8> {
    let mut entries = Vec::new();
    for (kind, pixels) in ICNS_ENTRIES {
        let Some(Drawing { png, .. }) = drawings.get(&pixels) else {
            continue;
        };
        entries.extend_from_slice(kind);
        entries.extend_from_slice(&(png.len() as u32 + 8).to_be_bytes());
        entries.extend_from_slice(png);
    }
    let mut out = b"icns".to_vec();
    out.extend_from_slice(&(entries.len() as u32 + 8).to_be_bytes());
    out.extend_from_slice(&entries);
    out
}

fn ico(drawings: &Drawings) -> Vec<u8> {
    let mut directory = Vec::new();
    let mut images = Vec::new();
    let first_offset = 6 + 16 * ICO_PIXELS.len();
    for pixels in ICO_PIXELS {
        let drawing = &drawings[&pixels];
        let data = if pixels == 256 {
            Cow::Borrowed(drawing.png.as_slice())
        } else {
            Cow::Owned(bitmap(&drawing.image))
        };
        let side = (pixels % 256) as u8;
        directory.extend_from_slice(&[side, side, 0, 0, 1, 0, 32, 0]);
        directory.extend_from_slice(&(data.len() as u32).to_le_bytes());
        directory.extend_from_slice(&((first_offset + images.len()) as u32).to_le_bytes());
        images.extend_from_slice(&data);
    }
    let mut out = vec![0, 0, 1, 0, ICO_PIXELS.len() as u8, 0];
    out.extend_from_slice(&directory);
    out.extend_from_slice(&images);
    out
}

fn bitmap(image: &RgbaImage) -> Vec<u8> {
    let side = image.width();
    let color_and_mask_height = side * 2;
    let mask_bytes = (side.div_ceil(32) * 4 * side) as usize;
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&side.to_le_bytes());
    out.extend_from_slice(&color_and_mask_height.to_le_bytes());
    out.extend_from_slice(&[1, 0, 32, 0]);
    out.extend_from_slice(&[0; 24]);
    for row in image.rows().rev() {
        for pixel in row {
            let [red, green, blue, alpha] = pixel.0;
            out.extend_from_slice(&[blue, green, red, alpha]);
        }
    }
    out.resize(out.len() + mask_bytes, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE_SVG: &[u8] = include_bytes!("../../../assets/app-icon/gpui-starter.svg");

    fn png_icon(width: u32, height: u32) -> AppIcon {
        let image = RgbaImage::from_pixel(width, height, image::Rgba([200, 40, 40, 255]));
        AppIcon {
            kind: Kind::Png,
            bytes: png(&image).unwrap(),
        }
    }

    #[test]
    fn one_svg_makes_every_platform_icon() {
        let icon = AppIcon {
            kind: Kind::Svg,
            bytes: TEMPLATE_SVG.to_vec(),
        };
        let files = icon.files("notes").unwrap();
        let bytes_of = |path: &str| {
            let path = format!("{ICON_DIR}/{path}");
            &files.iter().find(|file| file.path == path).unwrap().bytes
        };
        for pixels in HICOLOR_PIXELS {
            let png = bytes_of(&format!("hicolor/{pixels}x{pixels}/apps/notes.png"));
            let image = image::load_from_memory(png).unwrap();
            assert_eq!((image.width(), image.height()), (pixels, pixels));
        }
        let icns = bytes_of("notes.icns");
        assert_eq!(&icns[..4], b"icns");
        assert_eq!(icns[4..8], (icns.len() as u32).to_be_bytes());
        assert_eq!(bytes_of("notes.ico")[..6], [0, 0, 1, 0, 7, 0]);
        assert_eq!(bytes_of("source.svg"), TEMPLATE_SVG);
    }

    #[test]
    fn a_small_or_oblong_png_is_refused() {
        assert!(png_icon(512, 512).artwork().is_ok());
        assert!(png_icon(256, 256).artwork().is_err());
        assert!(png_icon(1024, 512).artwork().is_err());
    }

    #[test]
    fn a_512_pixel_png_is_not_enlarged() {
        let files = png_icon(512, 512).files("notes").unwrap();
        let icns = &files[1].bytes;
        assert!(!icns.windows(4).any(|kind| kind == b"ic10"));
    }
}
