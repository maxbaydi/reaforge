//! Из векторного рисунка — в пиксели.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, LazyLock, OnceLock};

use crate::fonts::{bundled_fonts, reaper_font_folders};
use image::{RgbaImage, imageops};
use project::{File, Fit, FontFile};
use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use resvg::usvg::fontdb::Database;
use resvg::usvg::{self, FontdbResolver, ImageHrefResolver, Options, Resolvers, Tree};

/// Шрифты компьютера: системные и те, что REAPER носит с собой. Загружаются,
/// когда впервые понадобятся.
static FONTS: LazyLock<Arc<Database>> = LazyLock::new(|| {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    for bytes in bundled_fonts(&reaper_font_folders()).into_values() {
        fonts.load_font_data(bytes);
    }
    Arc::new(fonts)
});
static FONT_RESOLVER: LazyLock<FontdbResolver> =
    LazyLock::new(|| FontdbResolver::new(|| FONTS.clone()));

/// Шрифты, которыми пишет тема: шрифты компьютера и файлы самого проекта.
#[derive(Clone, Default)]
pub(crate) struct Fonts {
    files: BTreeMap<String, FontFile>,
    /// Собирается, когда теме впервые понадобилась надпись.
    own: OnceLock<Arc<FontdbResolver>>,
}

impl Fonts {
    pub fn new(files: &BTreeMap<String, FontFile>) -> Self {
        Self {
            files: files.clone(),
            own: OnceLock::new(),
        }
    }

    fn resolver(&self) -> &FontdbResolver {
        if self.files.is_empty() {
            return &FONT_RESOLVER;
        }
        self.own.get_or_init(|| {
            let mut fonts = Database::clone(&FONTS);
            for file in self.files.values() {
                fonts.load_font_data(file.bytes().to_vec());
            }
            Arc::new(FontdbResolver::new(move || fonts))
        })
    }

    /// Рисует SVG с надписями, который собрала сама программа.
    pub fn render(&self, svg: &str) -> RgbaImage {
        let tree = parse(svg, self.resolver()).expect("собственная разметка верна");
        let size = tree.size().to_int_size();
        Artwork::Vector(Box::new(tree)).image(size.width(), size.height())
    }
}

impl PartialEq for Fonts {
    fn eq(&self, other: &Self) -> bool {
        self.files == other.files
    }
}

impl fmt::Debug for Fonts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.files.keys()).finish()
    }
}

/// Рисунок любого из поддерживаемых видов.
pub(crate) enum Artwork {
    Vector(Box<Tree>),
    Raster(Pixmap),
}

impl Artwork {
    pub fn open(file: &File) -> Result<Self, String> {
        match file.svg() {
            Some(text) => parse(text, &FONT_RESOLVER).map(|tree| Self::Vector(Box::new(tree))),
            None => Pixmap::decode_png(file.bytes())
                .map(Self::Raster)
                .map_err(|error| error.to_string()),
        }
    }

    /// Собственный размер рисунка.
    pub fn size(&self) -> (f32, f32) {
        match self {
            Self::Vector(tree) => (tree.size().width(), tree.size().height()),
            Self::Raster(pixmap) => (pixmap.width() as f32, pixmap.height() as f32),
        }
    }

    /// Рисует, растягивая до размера холста и поворачивая вокруг его центра.
    pub fn draw(&self, canvas: &mut Pixmap, degrees: f32) {
        let (width, height) = self.size();
        let (to_width, to_height) = (canvas.width() as f32, canvas.height() as f32);
        let transform = Transform::from_scale(to_width / width, to_height / height).post_rotate_at(
            degrees,
            to_width / 2.0,
            to_height / 2.0,
        );
        match self {
            Self::Vector(tree) => resvg::render(tree, transform, &mut canvas.as_mut()),
            Self::Raster(pixmap) => {
                let paint = PixmapPaint {
                    quality: FilterQuality::Bicubic,
                    ..PixmapPaint::default()
                };
                canvas.draw_pixmap(0, 0, pixmap.as_ref(), &paint, transform, None);
            }
        }
    }

    pub fn image(&self, width: u32, height: u32) -> RgbaImage {
        let mut canvas = canvas(width, height);
        self.draw(&mut canvas, 0.0);
        pixels(&canvas)
    }

    /// Рисунок, уложенный на место. `factor` — масштаб темы: точка текстуры
    /// растёт вместе с ним.
    pub fn fitted(&self, width: u32, height: u32, fit: Fit, factor: f32) -> RgbaImage {
        let (own_width, own_height) = self.size();
        let across = width as f32 / own_width;
        let along = height as f32 / own_height;
        let scale = match fit {
            Fit::Stretch => return self.image(width, height),
            Fit::Contain => across.min(along),
            Fit::Cover => across.max(along),
            Fit::Tile => factor,
        };
        let side = |length: f32| ((length * scale).round() as u32).max(1);
        let drawing = self.image(side(own_width), side(own_height));
        let mut image = RgbaImage::new(width, height);
        match fit {
            Fit::Tile => imageops::tile(&mut image, &drawing),
            _ => {
                let start = |whole: u32, part: u32| (i64::from(whole) - i64::from(part)) / 2;
                let left = start(width, drawing.width());
                let top = start(height, drawing.height());
                imageops::replace(&mut image, &drawing, left, top);
            }
        }
        image
    }
}

/// Рисует SVG, который собрала сама программа. Его размер — в пикселях.
pub(crate) fn render(svg: &str) -> RgbaImage {
    Fonts::default().render(svg)
}

pub(crate) fn canvas(width: u32, height: u32) -> Pixmap {
    Pixmap::new(width.max(1), height.max(1)).expect("размер картинки темы невелик")
}

/// Пиксели с обычной, не умноженной на цвет прозрачностью.
pub(crate) fn pixels(canvas: &Pixmap) -> RgbaImage {
    let mut image = RgbaImage::new(canvas.width(), canvas.height());
    for (from, to) in canvas.pixels().iter().zip(image.pixels_mut()) {
        let color = from.demultiply();
        to.0 = [color.red(), color.green(), color.blue(), color.alpha()];
    }
    image
}

/// Читается ли рисунок. Ошибка называет причину.
pub fn check(file: &File) -> Result<(), String> {
    Artwork::open(file).map(drop)
}

/// Нет ли у рисунка прозрачных мест. Знак закрашивается одним цветом, и от
/// такого остался бы сплошной квадрат.
pub fn is_solid(file: &File) -> bool {
    match Artwork::open(file) {
        Ok(Artwork::Raster(pixmap)) => pixmap.pixels().iter().all(|dot| dot.is_opaque()),
        _ => false,
    }
}

fn parse(svg: &str, fonts: &FontdbResolver) -> Result<Tree, String> {
    let resolvers = Resolvers {
        // Рисунок темы не должен читать другие файлы компьютера.
        image_href: ImageHrefResolver {
            resolve_data: ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _, _| None),
        },
        font: fonts,
    };
    Tree::from_str(svg, &Options::default(), &resolvers)
        .map_err(|error: usvg::Error| error.to_string())
}
