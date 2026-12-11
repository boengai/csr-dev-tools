//! A page as a viewer shows it, drawn from the PDF's own content stream and
//! nothing of ours: each `cm`, `q` and `Q` is read as the PDF reference says, an
//! image fills the unit square with its first row on top, and the page's
//! `/Rotate` turns the whole page clockwise. Where a mark of the stored image
//! ends up is then read off the pixels, so a test does not trust the matrix the
//! code made, only what a viewer would paint with it.

use lopdf::content::Content;
use lopdf::{Document, Object, ObjectId};

type Matrix = [f64; 6];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `outer` applied after `inner`, for points written as rows.
fn then(inner: Matrix, outer: Matrix) -> Matrix {
    [
        inner[0] * outer[0] + inner[1] * outer[2],
        inner[0] * outer[1] + inner[1] * outer[3],
        inner[2] * outer[0] + inner[3] * outer[2],
        inner[2] * outer[1] + inner[3] * outer[3],
        inner[4] * outer[0] + inner[5] * outer[2] + outer[4],
        inner[4] * outer[1] + inner[5] * outer[3] + outer[5],
    ]
}

fn number(object: &Object) -> f64 {
    f64::from(object.as_float().unwrap())
}

/// One image painted by a page: where its unit square goes, and its pixels.
struct Painted {
    ctm: Matrix,
    size: (u32, u32),
    /// `None` for a JPEG, whose pixels the test supplies.
    pixels: Option<Vec<u8>>,
}

pub(crate) struct Page {
    painted: Vec<Painted>,
    width: f64,
    height: f64,
    rotate: i64,
}

/// What a viewer shows: RGB, row by row, one pixel to the point.
pub(crate) struct Raster {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) rgb: Vec<[u8; 3]>,
}

fn xobject_pixels(document: &Document, id: ObjectId) -> ((u32, u32), Option<Vec<u8>>) {
    let stream = document.get_object(id).unwrap().as_stream().unwrap();
    let side = |key: &[u8]| u32::try_from(stream.dict.get(key).unwrap().as_i64().unwrap()).unwrap();
    let size = (side(b"Width"), side(b"Height"));
    if stream.filters().is_ok_and(|f| f == [b"DCTDecode"]) {
        return (size, None);
    }
    (size, Some(stream.decompressed_content().unwrap()))
}

pub(crate) fn pages(pdf: &[u8]) -> Vec<Page> {
    let document = Document::load_mem(pdf).unwrap();
    document
        .get_pages()
        .into_values()
        .map(|id| read_page(&document, id))
        .collect()
}

/// The page's named images, wherever its resources are kept.
pub(crate) fn xobjects(document: &Document, page: ObjectId) -> lopdf::Dictionary {
    let (resources, referenced) = document.get_page_resources(page).unwrap();
    let held = resources
        .or_else(|| referenced.first().and_then(|id| document.get_dictionary(*id).ok()))
        .unwrap();
    match held.get(b"XObject").unwrap() {
        Object::Reference(id) => document.get_dictionary(*id).unwrap().clone(),
        object => object.as_dict().unwrap().clone(),
    }
}

fn read_page(document: &Document, id: ObjectId) -> Page {
    let dictionary = document.get_dictionary(id).unwrap();
    let media = dictionary
        .get(b"MediaBox")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(number)
        .collect::<Vec<_>>();
    let images = xobjects(document, id);
    let content = Content::decode(&document.get_page_content(id)).unwrap();
    let mut stack = vec![IDENTITY];
    let mut painted = Vec::new();
    for operation in &content.operations {
        match operation.operator.as_str() {
            "q" => stack.push(*stack.last().unwrap()),
            "Q" => drop(stack.pop()),
            "cm" => {
                let values: Vec<f64> = operation.operands.iter().map(number).collect();
                let current = stack.last_mut().unwrap();
                *current = then(values.try_into().unwrap(), *current);
            }
            "Do" => {
                let name = operation.operands[0].as_name().unwrap();
                let reference = images.get(name).unwrap().as_reference().unwrap();
                let (size, pixels) = xobject_pixels(document, reference);
                painted.push(Painted {
                    ctm: *stack.last().unwrap(),
                    size,
                    pixels,
                });
            }
            _ => {}
        }
    }
    Page {
        painted,
        width: media[2],
        height: media[3],
        rotate: dictionary.get(b"Rotate").map_or(0, |r| r.as_i64().unwrap()),
    }
}

impl Page {
    pub(crate) fn rotate(&self) -> i64 {
        self.rotate
    }

    /// How many images the page paints.
    pub(crate) fn images(&self) -> usize {
        self.painted.len()
    }

    /// The page as it is shown. `jpeg` gives a JPEG's pixel at `(u, v)` of an
    /// image `(w, h)`, which a test cannot decode.
    pub(crate) fn render(&self, jpeg: &dyn Fn(u32, u32, u32, u32) -> [u8; 3]) -> Raster {
        let (w, h) = (self.width, self.height);
        let (shown_w, shown_h) = if self.rotate % 180 == 0 { (w, h) } else { (h, w) };
        let (columns, rows) = (shown_w as usize, shown_h as usize);
        let mut rgb = vec![[255; 3]; columns * rows];
        for painted in &self.painted {
            let [a, b, c, d, e, f] = painted.ctm;
            let det = a * d - b * c;
            for row in 0..rows {
                for column in 0..columns {
                    let (vx, vy) = (column as f64 + 0.5, row as f64 + 0.5);
                    // Back from the shown page to the page as it is written, y down.
                    let (x, y_down) = match self.rotate.rem_euclid(360) {
                        90 => (vy, h - vx),
                        180 => (w - vx, h - vy),
                        270 => (w - vy, vx),
                        _ => (vx, vy),
                    };
                    let y = h - y_down;
                    // Back through the matrix to the image's unit square.
                    let (px, py) = (x - e, y - f);
                    let s = (px * d - py * c) / det;
                    let t = (py * a - px * b) / det;
                    if !(0.0..1.0).contains(&s) || !(0.0..1.0).contains(&t) {
                        continue;
                    }
                    let (iw, ih) = painted.size;
                    let u = (s * f64::from(iw)) as u32;
                    let v = ((1.0 - t) * f64::from(ih)) as u32;
                    rgb[row * columns + column] = match &painted.pixels {
                        None => jpeg(u, v, iw, ih),
                        Some(bytes) => {
                            let at = ((v * iw + u) * 3) as usize;
                            [bytes[at], bytes[at + 1], bytes[at + 2]]
                        }
                    };
                }
            }
        }
        Raster {
            width: columns,
            height: rows,
            rgb,
        }
    }
}

/// The marked picture the browser tests draw: grey, a red square at the stored
/// top left and a blue one at the stored top right.
pub(crate) fn marked(u: u32, v: u32, w: u32, h: u32) -> [u8; 3] {
    let mark = (w.min(h) + 1) / 3;
    if v < mark && u < mark {
        [255, 0, 0]
    } else if v < mark && u >= w - mark {
        [0, 0, 255]
    } else {
        [128, 128, 128]
    }
}

/// A box of the page, in points from its top left corner.
#[derive(Clone, Copy)]
pub(crate) struct Crop {
    pub(crate) x0: usize,
    pub(crate) x1: usize,
    pub(crate) y0: usize,
    pub(crate) y1: usize,
}

/// Where the marks sit: the quarter of the picture's own box that holds each,
/// and the box's centre and size.
#[derive(Debug)]
pub(crate) struct Marks {
    pub(crate) red: &'static str,
    pub(crate) blue: &'static str,
    pub(crate) cx: f64,
    pub(crate) cy: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

#[derive(Default)]
struct Centroid {
    n: f64,
    x: f64,
    y: f64,
}

impl Centroid {
    fn add(&mut self, x: usize, y: usize) {
        self.n += 1.0;
        self.x += x as f64;
        self.y += y as f64;
    }

    fn corner(&self, middle: (f64, f64)) -> &'static str {
        if self.n == 0.0 {
            return "none";
        }
        match (self.y / self.n < middle.1, self.x / self.n < middle.0) {
            (true, true) => "tl",
            (true, false) => "tr",
            (false, true) => "bl",
            (false, false) => "br",
        }
    }
}

impl Raster {
    /// `main`'s `readMarks`, over `crop` or the whole page.
    pub(crate) fn marks(&self, crop: Option<Crop>) -> Marks {
        let crop = crop.unwrap_or(Crop {
            x0: 0,
            x1: self.width,
            y0: 0,
            y1: self.height,
        });
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (usize::MAX, usize::MAX, 0, 0);
        let (mut red, mut blue) = (Centroid::default(), Centroid::default());
        for y in crop.y0..crop.y1 {
            for x in crop.x0..crop.x1 {
                let [r, g, b] = self.rgb[y * self.width + x];
                let sum = u32::from(r) + u32::from(g) + u32::from(b);
                if sum < 690 {
                    (min_x, max_x) = (min_x.min(x), max_x.max(x));
                    (min_y, max_y) = (min_y.min(y), max_y.max(y));
                }
                if r > 170 && g < 90 && b < 90 {
                    red.add(x, y);
                }
                if b > 170 && r < 90 && g < 90 {
                    blue.add(x, y);
                }
            }
        }
        let middle = (
            (min_x + max_x) as f64 / 2.0 - crop.x0 as f64,
            (min_y + max_y) as f64 / 2.0 - crop.y0 as f64,
        );
        let local = |centroid: &Centroid| {
            let shifted = Centroid {
                n: centroid.n,
                x: centroid.x - centroid.n * crop.x0 as f64,
                y: centroid.y - centroid.n * crop.y0 as f64,
            };
            shifted.corner(middle)
        };
        Marks {
            red: local(&red),
            blue: local(&blue),
            cx: (min_x + max_x) as f64 / 2.0 + 0.5,
            cy: (min_y + max_y) as f64 / 2.0 + 0.5,
            width: (max_x - min_x + 1) as f64,
            height: (max_y - min_y + 1) as f64,
        }
    }
}
