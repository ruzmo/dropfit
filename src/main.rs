#![windows_subsystem = "windows"]
use eframe::egui::*;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::mpsc,
};

use egui_phosphor::regular as icons;
const INK: Color32 = Color32::from_rgb(24, 32, 53);
const DIM: Color32 = Color32::from_rgb(90, 106, 133);
const BLUE: Color32 = Color32::from_rgb(40, 93, 242);
const LINE: Color32 = Color32::from_rgb(218, 226, 241);
const PALE: Color32 = Color32::from_rgb(239, 243, 250);
const WHITE: Color32 = Color32::WHITE;
const ICON: &[u8] = include_bytes!("../assets/icon.png");
const ART: &[u8] = include_bytes!("../assets/drop.png");
fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let path = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join("Fonts");
    if let Ok(bytes) = fs::read(path.join("segoeui.ttf")) {
        fonts
            .font_data
            .insert("system".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "system".into());
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let mut bold = fonts.families[&FontFamily::Proportional].clone();
    if let Ok(bytes) = fs::read(path.join("segoeuib.ttf")) {
        fonts
            .font_data
            .insert("bold".into(), FontData::from_owned(bytes).into());
        bold.insert(0, "bold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("heading".into()), bold);
    ctx.set_fonts(fonts);
    ctx.set_visuals(Visuals::light());
    ctx.style_mut(|style| {
        style.visuals.override_text_color = Some(INK);
        style.visuals.faint_bg_color = Color32::from_rgb(248, 250, 254);
        style.visuals.selection.bg_fill = Color32::from_rgb(221, 233, 255);
        style.visuals.selection.stroke.color = BLUE;
        style.visuals.widgets.noninteractive.bg_stroke.color = LINE;
        style.visuals.widgets.inactive.weak_bg_fill = PALE;
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(15.));
    });
}
fn font(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("heading".into()))
}
fn texture(ctx: &Context, name: &str, data: &[u8]) -> TextureHandle {
    let rgba = image::load_from_memory(data).unwrap().to_rgba8();
    ctx.load_texture(
        name,
        ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba),
        TextureOptions::LINEAR,
    )
}
fn center(ui: &Ui, at: Pos2, s: &str, f: FontId, c: Color32) {
    ui.painter().text(at, Align2::CENTER_CENTER, s, f, c);
}
fn hit(ui: &Ui, r: Rect, key: &str) -> Response {
    let response = ui
        .interact(r, ui.id().with(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, key));
    if response.has_focus() {
        ui.painter().rect_stroke(
            r.expand(3.),
            12,
            Stroke::new(1.5_f32, BLUE),
            StrokeKind::Outside,
        );
    }
    response
}
fn shadow(ui: &Ui, r: Rect, rad: u8) {
    for i in 1..=5 {
        ui.painter().rect_filled(
            r.translate(vec2(0., 2.)).expand(i as f32),
            rad + i,
            Color32::from_rgba_unmultiplied(38, 78, 164, 5),
        );
    }
}
fn primary(ui: &Ui, r: Rect, label: &str, icon: &str) -> bool {
    let b = hit(ui, r, label);
    shadow(ui, r, 11);
    ui.painter().rect_filled(
        r,
        11,
        if b.hovered() {
            Color32::from_rgb(26, 74, 219)
        } else {
            BLUE
        },
    );
    let width = ui
        .painter()
        .layout_no_wrap(label.into(), font(16.), WHITE)
        .size()
        .x;
    center(ui, r.center() - vec2(15., 0.), label, font(16.), WHITE);
    center(
        ui,
        r.center() + vec2(width / 2. + 7., 0.),
        icon,
        FontId::proportional(21.),
        WHITE,
    );
    b.clicked()
}

use dropfit::Preview;
use std::sync::Arc;
const SAMPLE: &[u8] = include_bytes!("../assets/sample.png");
const GREEN: Color32 = Color32::from_rgb(9, 119, 84);
const RED: Color32 = Color32::from_rgb(179, 47, 54);
struct ResultView {
    preview: Preview,
    images: [TextureHandle; 2],
}
impl ResultView {
    fn new(ctx: &Context, p: Preview) -> Self {
        let images = [&p.before, &p.after].map(|im| {
            ctx.load_texture(
                "photo",
                ColorImage::from_rgb([im.width() as _, im.height() as _], im.as_raw()),
                TextureOptions::LINEAR,
            )
        });
        Self { preview: p, images }
    }
}
#[derive(Default)]
struct App {
    logo: Option<TextureHandle>,
    art: Option<TextureHandle>,
    name: String,
    source: Option<Arc<[u8]>>,
    limit: String,
    job: Option<mpsc::Receiver<Result<Preview, String>>>,
    view: Option<ResultView>,
    original: bool,
    notice: String,
    saved: bool,
    shot: u8,
}
fn limit_bytes(input: &str) -> Option<usize> {
    input
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|n| (10..=100000).contains(n))
        .map(|n| n * 1000)
}
fn size(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.2} MB", n as f64 / 1e6)
    } else {
        format!("{:.1} KB", n as f64 / 1000.)
    }
}
fn write_copy(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let mut out = fs::File::create_new(path)?;
    out.write_all(data)?;
    out.sync_all()
}
impl App {
    fn clear(&mut self) {
        self.source = None;
        self.view = None;
        self.notice.clear();
        self.saved = false;
        self.name.clear();
        self.original = false;
    }
    fn load(&mut self, ctx: &Context, name: String, bytes: Arc<[u8]>) {
        self.clear();
        self.source = Some(bytes);
        self.name = name;
        self.run(ctx)
    }
    fn file(&mut self, ctx: &Context, path: PathBuf) {
        self.clear();
        let Ok(meta) = path.metadata() else {
            self.notice = "Unable to read this file.".into();
            return;
        };
        if !meta.is_file() || meta.len() > 100_000_000 {
            self.notice = "Choose one image up to 100 MB.".into();
            return;
        }
        match fs::read(&path) {
            Ok(bytes) => self.load(
                ctx,
                path.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                bytes.into(),
            ),
            Err(_) => self.notice = "Couldn’t open that file.".into(),
        }
    }
    fn browse(&mut self, ctx: &Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Photos", &["jpg", "jpeg", "png"])
            .pick_file()
        {
            self.file(ctx, path)
        }
    }
    fn run(&mut self, ctx: &Context) {
        self.notice.clear();
        self.view = None;
        self.saved = false;
        self.original = false;
        let Some(data) = self.source.clone() else {
            return;
        };
        let Some(cap) = limit_bytes(&self.limit) else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.job = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(dropfit::process(&data, cap));
            ctx.request_repaint();
        });
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(rx) = &self.job else { return };
        let res = match rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("Unable to process this file.".into()),
        };
        self.job = None;
        match res {
            Ok(p) => self.view = Some(ResultView::new(ctx, p)),
            Err(e) => {
                self.clear();
                self.notice = e
            }
        }
    }
    fn save(&mut self) {
        let Some(v) = &self.view else { return };
        let Some(cap) = limit_bytes(&self.limit) else {
            return;
        };
        if v.preview.result.data.len() >= cap {
            return;
        }
        let Some(mut path) = rfd::FileDialog::new()
            .add_filter("JPEG", &["jpg", "jpeg"])
            .set_file_name(format!("{}-fit.jpg", self.name))
            .save_file()
        else {
            return;
        };
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("jpeg") || e.eq_ignore_ascii_case("jpg"))
        {
            path.set_extension("jpg");
        }
        self.saved = false;
        match write_copy(&path, &v.preview.result.data) {
            Ok(()) => {
                self.saved = true;
                self.notice = "Saved a new JPEG. Your original is unchanged.".into()
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                self.notice = "File already exists. Choose a different name.".into()
            }
            Err(_) => self.notice = "Couldn’t save. Check the destination folder.".into(),
        }
    }
    fn draw(&mut self, ctx: &Context) {
        self.poll(ctx);
        if self.shot > 0 {
            if self.shot == 4 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()))
            }
            self.shot = self.shot.saturating_add(1);
            ctx.request_repaint();
            for e in ctx.input(|i| i.events.clone()) {
                if let Event::Screenshot { image, .. } = e {
                    let mut out = std::io::Cursor::new(Vec::new());
                    image::DynamicImage::ImageRgba8(
                        image::RgbaImage::from_raw(
                            image.width() as _,
                            image.height() as _,
                            image.pixels.iter().flat_map(|p| p.to_array()).collect(),
                        )
                        .unwrap(),
                    )
                    .write_to(&mut out, image::ImageFormat::Png)
                    .unwrap();
                    let _ = write_copy(Path::new("preview.png"), out.get_ref());
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
        let busy = self.job.is_some();
        let drag = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let files = ctx.input(|i| i.raw.dropped_files.clone());
        if !busy && !files.is_empty() {
            if files.len() == 1 {
                if let Some(path) = files[0].path.clone() {
                    self.file(ctx, path)
                }
            } else {
                self.saved = false;
                self.notice = "Drop one image at a time.".into();
            }
        }
        let busy = self.job.is_some();
        CentralPanel::default()
            .frame(Frame::NONE.fill(WHITE))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let width = (rect.width() - 64.).min(540.);
                let x = rect.center().x;
                let left = x - width / 2.;
                let right = x + width / 2.;
                let y = (rect.height() - 625.).max(0.) * 0.45;
                let at = |a: f32, b: f32| pos2(x + a, y + b);
                let block = |a, b, w, h| Rect::from_center_size(at(a, b), vec2(w, h));
                let logo = self.logo.get_or_insert_with(|| texture(ctx, "icon", ICON));
                let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
                ui.painter().image(
                    logo.id(),
                    Rect::from_min_size(pos2(left, y + 22.), vec2(33., 33.)),
                    uv,
                    WHITE,
                );
                ui.painter().text(
                    pos2(left + 43., y + 38.),
                    Align2::LEFT_CENTER,
                    "DropFit",
                    font(23.),
                    INK,
                );
                let offline = block(width / 2. - 58., 39., 116., 30.);
                ui.painter()
                    .rect_filled(offline, 16, Color32::from_rgb(232, 248, 241));
                center(
                    ui,
                    offline.center(),
                    &format!("{}  Local only", icons::LOCK_SIMPLE),
                    FontId::proportional(14.),
                    GREEN,
                );
                let panel = block(0., 214., width, 273.);
                let bg = Color32::from_rgb(245, 249, 255);
                ui.painter()
                    .rect_filled(panel, 18, if drag { PALE } else { bg });
                ui.painter().rect_stroke(
                    panel,
                    18,
                    Stroke::new(
                        1.2_f32,
                        if drag {
                            BLUE
                        } else {
                            Color32::from_rgb(201, 219, 251)
                        },
                    ),
                    StrokeKind::Inside,
                );
                if drag && !busy {
                    center(ui, panel.center(), "Release to open image", font(23.), BLUE);
                } else if let Some(v) = &self.view {
                    let tex = &v.images[if self.original { 0 } else { 1 }];
                    let wh = tex.size_vec2();
                    let scale = ((width - 26.) / wh.x).min(187. / wh.y);
                    let picture = Rect::from_center_size(at(0., 185.), wh * scale);
                    ui.painter().image(tex.id(), picture, uv, WHITE);
                    for (i, title) in ["Original", "JPEG"].iter().enumerate() {
                        let r = block((i as f32 - 0.5) * 89., 310., 86., 33.);
                        if self.original == (i == 0) {
                            shadow(ui, r, 8);
                            ui.painter().rect_filled(r, 8, WHITE);
                        }
                        let b = hit(ui, r, title);
                        center(
                            ui,
                            r.center(),
                            title,
                            FontId::proportional(14.),
                            if self.original == (i == 0) || b.hovered() {
                                BLUE
                            } else {
                                DIM
                            },
                        );
                        if b.clicked() {
                            self.original = i == 0
                        }
                    }
                    let change = hit(ui, block(width / 2. - 48., 310., 84., 34.), "Change image");
                    center(
                        ui,
                        change.rect.center(),
                        "Change",
                        FontId::proportional(14.),
                        BLUE,
                    );
                    if change.clicked() {
                        self.browse(ctx)
                    }
                } else if busy {
                    ui.put(block(0., 192., 35., 35.), Spinner::new().color(BLUE));
                    center(ui, at(0., 240.), "Finding the best fit…", font(19.), INK);
                } else {
                    let art = self.art.get_or_insert_with(|| texture(ctx, "art", ART));
                    ui.painter()
                        .image(art.id(), block(0., 166., 255., 144.), uv, WHITE);
                    let b = hit(ui, panel, "Browse images");
                    center(
                        ui,
                        at(0., 262.),
                        if self.source.is_some() {
                            "Image ready"
                        } else {
                            "Drop your image here"
                        },
                        font(24.),
                        if b.hovered() { BLUE } else { INK },
                    );
                    center(
                        ui,
                        at(0., 298.),
                        "JPEG or PNG   ·   Up to 100 MB",
                        FontId::proportional(15.),
                        DIM,
                    );
                    if b.clicked() {
                        self.browse(ctx)
                    }
                }
                let busy = self.job.is_some();
                ui.painter().text(
                    pos2(left, y + 388.),
                    Align2::LEFT_CENTER,
                    "Upload limit",
                    font(17.),
                    INK,
                );
                let edit = Rect::from_min_size(pos2(right - 119., y + 370.), vec2(119., 36.));
                ui.painter().rect_filled(edit, 9, PALE);
                center(ui, pos2(right - 24., y + 388.), "KB", font(14.), DIM);
                let mut trigger = false;
                ui.add_enabled_ui(!busy, |ui| {
                    let res = ui.put(
                        edit.shrink2(vec2(5., 2.)).with_max_x(right - 39.),
                        TextEdit::singleline(&mut self.limit)
                            .frame(false)
                            .margin(Margin::symmetric(6, 6))
                            .char_limit(6)
                            .hint_text("Custom"),
                    );
                    if res.changed() {
                        self.view = None;
                        self.notice.clear();
                        self.saved = false;
                    }
                    if res.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter)) {
                        trigger = true;
                    }
                });
                let step = (width + 8.) / 5.;
                for (i, (label, kb)) in [
                    ("50 KB", "50"),
                    ("200 KB", "200"),
                    ("500 KB", "500"),
                    ("1 MB", "1000"),
                    ("5 MB", "5000"),
                ]
                .iter()
                .enumerate()
                {
                    let r = block((i as f32 - 2.) * step, 441., step - 8., 40.);
                    let b = hit(ui, r, label);
                    let chosen = self.limit == *kb;
                    let hi = chosen || (b.hovered() && !busy);
                    ui.painter().rect_filled(
                        r,
                        10,
                        if hi {
                            Color32::from_rgb(236, 243, 255)
                        } else {
                            WHITE
                        },
                    );
                    ui.painter().rect_stroke(
                        r,
                        10,
                        Stroke::new(1.2_f32, if hi { BLUE } else { LINE }),
                        StrokeKind::Inside,
                    );
                    center(
                        ui,
                        r.center(),
                        label,
                        FontId::proportional(15.),
                        if hi { BLUE } else { DIM },
                    );
                    if b.clicked() && !busy {
                        self.limit = kb.to_string();
                        trigger = true;
                    }
                }
                if trigger && !busy {
                    self.run(ctx)
                }
                let invalid = limit_bytes(&self.limit).is_none();
                if invalid {
                    center(
                        ui,
                        at(0., 491.),
                        "Enter a whole number from 10 to 100,000 KB.",
                        FontId::proportional(14.),
                        RED,
                    );
                } else if let Some(v) = &self.view {
                    let p = &v.preview;
                    let n = p.result.data.len();
                    let (w, h) = if self.original {
                        p.original
                    } else {
                        p.result.dimensions
                    };
                    let label =
                        format!("{}  →  {}    ·    {} × {} px", size(p.size), size(n), w, h);
                    let r = hit(ui, block(0., 491., width, 36.), "Size details");
                    center(
                        ui,
                        r.rect.center(),
                        &label,
                        FontId::proportional(15.),
                        GREEN,
                    );
                    r.on_hover_text(format!(
                        "{}  ·  {} bytes  ·  JPEG quality {}",
                        self.name, n, p.result.quality
                    ));
                } else {
                    center(
                        ui,
                        at(0., 491.),
                        "JPEG output   ·   Transparency becomes white",
                        FontId::proportional(14.),
                        DIM,
                    );
                }
                if self.job.is_some() || invalid {
                    let r = block(0., 544., width, 50.);
                    ui.painter().rect_filled(r, 11, PALE);
                    center(
                        ui,
                        r.center(),
                        if invalid {
                            "Set an upload limit"
                        } else {
                            "Compressing…"
                        },
                        font(16.),
                        DIM,
                    );
                } else if self.view.is_some() {
                    if primary(
                        ui,
                        block(0., 544., width, 50.),
                        "Save JPEG",
                        icons::DOWNLOAD_SIMPLE,
                    ) {
                        self.save()
                    }
                } else if self.source.is_some() {
                    if primary(
                        ui,
                        block(0., 544., width, 50.),
                        "Fit to limit",
                        icons::ARROWS_IN_SIMPLE,
                    ) {
                        self.run(ctx)
                    }
                } else if primary(
                    ui,
                    block(0., 544., width, 50.),
                    "Choose image",
                    icons::FOLDER_OPEN,
                ) {
                    self.browse(ctx)
                }
                if !self.notice.is_empty() {
                    let r = hit(ui, block(0., 595., width, 33.), "Dismiss message");
                    ui.painter().with_clip_rect(r.rect).text(
                        r.rect.center(),
                        Align2::CENTER_CENTER,
                        &self.notice,
                        FontId::proportional(14.),
                        if self.saved { GREEN } else { RED },
                    );
                    if r.on_hover_text(&self.notice).clicked() {
                        self.notice.clear()
                    }
                } else if self.job.is_none() {
                    let label = if self.source.is_some() {
                        "Clear image"
                    } else {
                        "Try a sample"
                    };
                    let b = hit(ui, block(0., 595., 132., 32.), label);
                    center(
                        ui,
                        b.rect.center(),
                        label,
                        FontId::proportional(14.),
                        if b.hovered() { BLUE } else { DIM },
                    );
                    if b.clicked() {
                        if self.source.is_some() {
                            self.clear()
                        } else {
                            self.load(ctx, "Mountain lake".into(), Arc::from(SAMPLE))
                        }
                    }
                }
            });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx)
    }
}
fn main() -> eframe::Result {
    let mut app = App {
        limit: "200".into(),
        ..Default::default()
    };
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([556., 634.])
            .with_min_inner_size([475., 620.])
            .with_icon(eframe::icon_data::from_png_bytes(ICON).unwrap()),
        ..Default::default()
    };
    eframe::run_native(
        "DropFit",
        opts,
        Box::new(move |cc| {
            setup(&cc.egui_ctx);
            for arg in std::env::args().skip(1) {
                if arg == "--preview" || arg == "--preview-result" {
                    app.shot = 1;
                    if arg == "--preview-result" {
                        app.limit = "50".into();
                        app.source = Some(Arc::from(SAMPLE));
                        app.name = "Mountain lake".into();
                        app.view = Some(ResultView::new(
                            &cc.egui_ctx,
                            dropfit::process(SAMPLE, 50000).unwrap(),
                        ));
                    }
                } else if Path::new(&arg).is_file() {
                    app.file(&cc.egui_ctx, PathBuf::from(arg));
                    break;
                }
            }
            Ok(Box::new(app))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds() {
        assert_eq!(limit_bytes("50"), Some(50000));
        for s in ["", "-1", "100001", "0", "1.5"] {
            assert_eq!(limit_bytes(s), None)
        }
    }
    #[test]
    fn protects_files() {
        let p = std::env::temp_dir().join(format!("dropfit-{}.jpg", std::process::id()));
        write_copy(&p, b"original").unwrap();
        assert!(write_copy(&p, b"changed").is_err());
        assert_eq!(fs::read(&p).unwrap(), b"original");
        fs::remove_file(p).unwrap();
    }
}
#[cfg(test)]
mod interaction {
    use super::*;
    #[test]
    fn try_sample_and_save() {
        let ctx = Context::default();
        setup(&ctx);
        let mut app = App {
            limit: "200".into(),
            ..Default::default()
        };
        let frame = |events: Vec<Event>, app: &mut App| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(556., 634.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.draw(ctx));
        };
        let click = |pos: Pos2, app: &mut App| {
            frame(vec![Event::PointerMoved(pos)], app);
            for pressed in [true, false] {
                frame(
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                    app,
                )
            }
            frame(vec![], app);
        };
        frame(vec![], &mut app);
        click(pos2(73., 445.), &mut app);
        assert_eq!(app.limit, "50");
        click(pos2(280., 598.), &mut app);
        let start = std::time::Instant::now();
        while app.job.is_some() && start.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            frame(vec![], &mut app)
        }
        let data = &app.view.as_ref().expect("preview").preview.result.data;
        assert!(data.len() < 50_000);
        let file = std::env::temp_dir().join(format!("dropfit-sample-{}.jpg", std::process::id()));
        write_copy(&file, data).unwrap();
        assert_eq!(
            dropfit::decode(&fs::read(&file).unwrap())
                .unwrap()
                .dimensions(),
            app.view.as_ref().unwrap().preview.result.dimensions
        );
        fs::remove_file(file).unwrap();
        click(pos2(232., 315.), &mut app);
        assert!(app.original);
        click(pos2(280., 598.), &mut app);
        assert!(app.source.is_none());
    }
}
