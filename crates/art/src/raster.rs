//! Из векторного рисунка — в пиксели.

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};

use image::RgbaImage;
use project::File;
use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use resvg::usvg::fontdb::Database;
use resvg::usvg::{self, FontdbResolver, ImageHrefResolver, Options, Resolvers, Tree};

/// Системные шрифты. Загружаются, когда впервые понадобятся.
static FONTS: LazyLock<Arc<Database>> = LazyLock::new(|| {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    Arc::new(fonts)
});
static FONT_RESOLVER: LazyLock<FontdbResolver> =
    LazyLock::new(|| FontdbResolver::new(|| FONTS.clone()));

/// Названия шрифтов этого компьютера по алфавиту.
pub fn font_faces() -> Vec<String> {
    let families = FONTS.faces().filter_map(|face| face.families.first());
    let names: BTreeSet<&String> = families.map(|(name, _)| name).collect();
    names.into_iter().cloned().collect()
}

/// Рисунок любого из поддерживаемых видов.
pub(crate) enum Artwork {
    Vector(Box<Tree>),
    Raster(Pixmap),
}

impl Artwork {
    pub fn open(file: &File) -> Result<Self, String> {
        match file.svg() {
            Some(text) => parse(text).map(|tree| Self::Vector(Box::new(tree))),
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
}

/// Рисует SVG, который собрала сама программа. Его размер — в пикселях.
pub(crate) fn render(svg: &str) -> RgbaImage {
    let tree = parse(svg).expect("собственная разметка верна");
    let size = tree.size().to_int_size();
    Artwork::Vector(Box::new(tree)).image(size.width(), size.height())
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

fn parse(svg: &str) -> Result<Tree, String> {
    let resolvers = Resolvers {
        // Рисунок темы не должен читать другие файлы компьютера.
        image_href: ImageHrefResolver {
            resolve_data: ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _, _| None),
        },
        font: &*FONT_RESOLVER,
    };
    Tree::from_str(svg, &Options::default(), &resolvers)
        .map_err(|error: usvg::Error| error.to_string())
}
