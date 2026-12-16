//! ui.rs — Bento Grids: состояние, сетка, отрисовка, ввод.
//! Сетка 8 px, палитра и типоразмеры плиток — по docs/pdfcat-solution.md §5.

use crate::arena::ROOT_SENTINEL;
use crate::bm25::Bm25;
use crate::domain::Catalog;
use crate::ports::Searcher;
use crate::win::*;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub const HEADER_H: i32 = 56;
pub const STATUS_H: i32 = 28;
pub const LEFT_W: i32 = 472;
pub const BOTTOM_H: i32 = 360;
pub const STATS_W: i32 = 232;

pub const BG: u32 = 0x0F1115;
pub const TILE: u32 = 0x171A21;
pub const HOVER: u32 = 0x1E2530;
pub const BORDER: u32 = 0x2A3140;
pub const TEXT: u32 = 0xE6EAF2;
pub const MUTED: u32 = 0x9AA6B8;
pub const ACCENT: u32 = 0x6EE7F9;
pub const OK: u32 = 0x34D399;
pub const BAD: u32 = 0xFB7185;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Tree,
    Graph,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Focus {
    None,
    Search,
}

/// Имя листа пути («Z:\a\b» → «b»); для корня остаётся полный путь.
fn leaf(path: &str) -> &str {
    match path.rfind('\\') {
        Some(i) if i + 1 < path.len() => &path[i + 1..],
        _ => path,
    }
}

pub enum TreeItem {
    Dir { dir_id: u32, depth: u32, name: String },
    File { doc_id: u32, depth: u32, name: String },
}

pub struct Tile {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub title: &'static str,
}

pub struct UiState {
    pub mode: Mode,
    pub focus: Focus,
    pub query: String,
    pub caret: usize,
    pub results: Vec<(u32, f64)>,
    pub selected: Option<u32>,
    pub preview: Option<(u32, String)>,
    pub pv: Option<crate::render_pdf::PdfRender>,
    pub pv_page: usize,
    pub pv_zoom: f64,
    pub pv_offx: f64,
    pub pv_offy: f64,
    pub pv_btn_prev: (i32, i32, i32, i32),
    pub pv_btn_next: (i32, i32, i32, i32),
    pub catalog: Catalog,
    /// Кэш BM25-индекса: раньше грузился с диска на каждый Enter (v0.6).
    pub index: Option<Bm25>,
    pub index_loaded: bool,
    pub db: PathBuf,
    pub scroll_tree: i32,
    pub scroll_results: i32,
    pub scroll_preview: i32,
    pub status: String,
    pub reload_requested: bool,
    /// Кэш структуры графа (v0.6): parent → дети-каталоги (по имени), parent → первые файлы.
    pub graph_dirs: Option<std::collections::HashMap<u32, Vec<u32>>>,
    pub graph_files: Option<std::collections::HashMap<u32, Vec<u32>>>,
    /// Прямоугольники узлов графа (dir, x, y, w, h) — заполняются в draw_graph (v0.7).
    pub graph_nodes: Vec<(u32, i32, i32, i32, i32)>,
    pub stats: Stats,
    pub tree: Vec<TreeItem>,
    pub w: i32,
    pub h: i32,
    // Прямоугольники для hit-тестов (обновляются в draw_frame)
    pub r_search: (i32, i32, i32, i32),
    pub r_tree: (i32, i32, i32, i32),
    pub r_results: (i32, i32, i32, i32),
    pub r_stats: (i32, i32, i32, i32),
    pub r_preview: (i32, i32, i32, i32),
    pub btn_mode_tree: (i32, i32, i32, i32),
    pub btn_mode_graph: (i32, i32, i32, i32),
    pub btn_scan: (i32, i32, i32, i32),
    pub btn_index: (i32, i32, i32, i32),
}

#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub dirs: u32,
    pub files: u32,
    pub errors: u32,
}

impl UiState {
    pub fn load_or_empty(db: &PathBuf) -> Self {
        let cat_path = db.join("catalog.pdfcat");
        let idx_path = db.join("index.pdfcat");
        let mut s = Self {
            mode: Mode::Tree,
            focus: Focus::None,
            query: String::new(),
            caret: 0,
            results: Vec::new(),
            selected: None,
            preview: None,
            pv: None,
            pv_page: 0,
            pv_zoom: 0.0,
            pv_offx: 0.0,
            pv_offy: 0.0,
            pv_btn_prev: (0, 0, 0, 0),
            pv_btn_next: (0, 0, 0, 0),
            catalog: Catalog::load(cat_path.to_str().unwrap_or("catalog.pdfcat")).unwrap_or_default(),
            index: None,
            index_loaded: idx_path.exists(),
            db: db.to_path_buf(),
            scroll_tree: 0,
            scroll_results: 0,
            scroll_preview: 0,
            status: String::new(),
            reload_requested: false,
            graph_dirs: None,
            graph_files: None,
            graph_nodes: Vec::new(),
            stats: Stats::default(),
            tree: Vec::new(),
            w: 1440,
            h: 900,
            r_search: (0, 0, 0, 0),
            r_tree: (0, 0, 0, 0),
            r_results: (0, 0, 0, 0),
            r_stats: (0, 0, 0, 0),
            r_preview: (0, 0, 0, 0),
            btn_mode_tree: (0, 0, 0, 0),
            btn_mode_graph: (0, 0, 0, 0),
            btn_scan: (0, 0, 0, 0),
            btn_index: (0, 0, 0, 0),
        };
        s.rebuild_tree();
        s.set_status(&format!(
            "каталог: {} записей, {} каталогов · Ctrl+F поиск · кнопка «Сканировать…» — начать с диска",
            s.catalog.entries.len(),
            s.catalog.dirs.len()
        ));
        s
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        self.w = w;
        self.h = h;
    }

    pub fn set_status(&mut self, s: &str) {
        self.status = s.to_string();
    }

    pub fn rebuild_tree(&mut self) {
        self.tree = tree_items(&self.catalog);
        self.stats.dirs = self.catalog.dirs.len() as u32;
        self.stats.files = self.catalog.entries.len() as u32;
    }
}

/// Плоский список дерева каталога: DFS в порядке имён (каталог → его файлы → его дети).
/// v0.6: O(N log N) — раньше O(N²) (фильтр по всем каталогам на каждый узел).
pub fn tree_items(cat: &Catalog) -> Vec<TreeItem> {
    let mut items = Vec::new();
    let root = cat.root;
    if root == ROOT_SENTINEL {
        return items;
    }
    let n_dirs = cat.dirs.len();
    let n_files = cat.entries.len();
    let mut names: Vec<String> = Vec::with_capacity(n_dirs);
    for d in 0..n_dirs as u32 {
        let (o, l) = cat.dirs.path[d as usize];
        let full = cat.arena.get(o, l);
        names.push(if d == cat.root { full.to_string() } else { leaf(full).to_string() });
    }
    let mut dir_kids: Vec<Vec<u32>> = vec![Vec::new(); n_dirs];
    for d in 0..n_dirs as u32 {
        let p = cat.dirs.parent[d as usize];
        if p != ROOT_SENTINEL && (p as usize) < n_dirs {
            dir_kids[p as usize].push(d);
        }
    }
    for v in dir_kids.iter_mut() {
        v.sort_by(|a, b| names[*a as usize].cmp(&names[*b as usize]));
    }
    let mut file_kids: Vec<Vec<(u32, String)>> = vec![Vec::new(); n_dirs];
    for e in 0..n_files as u32 {
        let p = cat.entries.parent[e as usize];
        if (p as usize) < n_dirs {
            let (o, l) = cat.entries.name[e as usize];
            file_kids[p as usize].push((e, cat.arena.get(o, l).to_string()));
        }
    }
    for v in file_kids.iter_mut() {
        v.sort_by(|a, b| a.1.cmp(&b.1));
    }
    let mut stack: Vec<(u32, u32)> = vec![(root, 0)];
    while let Some((d, depth)) = stack.pop() {
        items.push(TreeItem::Dir { dir_id: d, depth, name: names[d as usize].clone() });
        for (id, name) in &file_kids[d as usize] {
            items.push(TreeItem::File { doc_id: *id, depth: depth + 1, name: name.clone() });
        }
        for k in dir_kids[d as usize].iter().rev() {
            stack.push((*k, depth + 1));
        }
    }
    items
}

// ---------------------------------------------------------------- ввод

pub fn on_click(c: &mut Ctx, x: i32, y: i32) {
    let ui = &mut c.ui;
    let (bx, by, bw, bh) = ui.btn_mode_tree;
    if x >= bx && x < bx + bw && y >= by && y < by + bh {
        ui.mode = Mode::Tree;
        return;
    }
    let (bx, by, bw, bh) = ui.btn_mode_graph;
    if x >= bx && x < bx + bw && y >= by && y < by + bh {
        ui.mode = Mode::Graph;
        return;
    }
    let (bx, by, bw, bh) = ui.btn_scan;
    if x >= bx && x < bx + bw && y >= by && y < by + bh {
        if let Some(root) = pick_folder(c.hwnd) {
            do_scan(c, root);
        }
        return;
    }
    let (ix, iy, iw, ih) = ui.btn_index;
    if x >= ix && x < ix + iw && y >= iy && y < iy + ih {
        do_index(c);
        return;
    }
    let (sx, sy, sw, sh) = ui.r_search;
    if x >= sx && x < sx + sw && y >= sy && y < sy + sh {
        ui.focus = Focus::Search;
        // Каретка по позиции клика (ширина символа 15pt ≈ 9 px — как text_w).
        let rel = (x - (sx + 20)).max(0) as usize;
        let mut want = rel / 9;
        let chars = ui.query.chars().count();
        if want > chars {
            want = chars;
        }
        ui.caret = ui.query.char_indices().nth(want).map(|(i, _)| i).unwrap_or(ui.query.len());
        return;
    }
    let (tx, ty, tw, th) = ui.r_tree;
    if x >= tx && x < tx + tw && y >= ty && y < ty + th {
        ui.focus = Focus::None;
        if ui.mode == Mode::Graph {
            // v0.7: клик по узлу графа показывает его файлы в «Результатах».
            let hit = ui
                .graph_nodes
                .iter()
                .find(|&&(_, nx, ny, nw, nh)| x >= nx && x < nx + nw && y >= ny && y < ny + nh)
                .map(|t| t.0);
            if let Some(d) = hit {
                show_dir_files(ui, d);
            }
            return;
        }
        let row_h = 22;
        let idx = ((y - ty - 34 + ui.scroll_tree) / row_h) as isize;
        if idx >= 0 {
            match ui.tree.get(idx as usize) {
                Some(TreeItem::File { doc_id, .. }) => {
                    ui.selected = Some(*doc_id);
                    load_preview(ui, *doc_id);
                }
                Some(TreeItem::Dir { dir_id, .. }) => show_dir_files(ui, *dir_id),
                None => {}
            }
        }
        return;
    }
    let (rx, ry, rw, rh) = ui.r_results;
    if x >= rx && x < rx + rw && y >= ry && y < ry + rh {
        ui.focus = Focus::None;
        let row_h = 24; // как в отрисовке draw_frame (раньше 26 — клик промахивался)
        let idx = ((y - ry - 34 + ui.scroll_results) / row_h) as isize;
        if idx >= 0 && (idx as usize) < ui.results.len() {
            let doc = ui.results[idx as usize].0;
            ui.selected = Some(doc);
            load_preview(ui, doc);
        }
        return;
    }
    let (px, py, pw, ph) = ui.r_preview;
    if x >= px && x < px + pw && y >= py && y < py + ph {
        let (ax, ay, aw, ah) = ui.pv_btn_prev;
        if x >= ax && x < ax + aw && y >= ay && y < ay + ah {
            if let Some(pv) = ui.pv.as_mut() {
                pv.page_step(-1);
            }
            return;
        }
        let (nx, ny, nw, nh) = ui.pv_btn_next;
        if x >= nx && x < nx + nw && y >= ny && y < ny + nh {
            if let Some(pv) = ui.pv.as_mut() {
                pv.page_step(1);
            }
            return;
        }
        ui.focus = Focus::None;
    }
    ui.focus = Focus::None;
}

pub fn on_dbl_click(c: &mut Ctx, x: i32, y: i32) {
    // Двойной клик по файлу в дереве или в результатах — открыть PDF (только чтение)
    let ui = &mut c.ui;
    // v0.7: двойной клик по странице в превью — сброс зума к «по ширине».
    {
        let (px, py, pw, ph) = ui.r_preview;
        if x >= px && x < px + pw && y >= py && y < py + ph && ui.pv.is_some() {
            ui.pv_zoom = 0.0;
            ui.pv_offy = 0.0;
            return;
        }
    }
    let (tx, ty, tw, th) = ui.r_tree;
    let row_h = 22;
    if x >= tx && x < tx + tw && y >= ty && y < ty + th {
        let idx = ((y - ty - 34 + ui.scroll_tree) / row_h) as isize;
        if let Some(TreeItem::File { doc_id, .. }) = ui.tree.get(idx.max(0) as usize) {
            let path = ui.catalog.entry_path(*doc_id).to_string();
            open_pdf(&path);
            ui.set_status(&format!("открыт: {path}"));
            return;
        }
    }
    let (rx, ry, rw, rh) = ui.r_results;
    if x >= rx && x < rx + rw && y >= ry && y < ry + rh {
        let idx = ((y - ry - 34 + ui.scroll_results) / 24) as isize;
        if idx >= 0 && (idx as usize) < ui.results.len() {
            let doc = ui.results[idx as usize].0;
            let path = ui.catalog.entry_path(doc).to_string();
            open_pdf(&path);
            ui.set_status(&format!("открыт: {path}"));
        }
    }
}

pub fn on_wheel(c: &mut Ctx, x: i32, y: i32, delta: i32) {
    let ui = &mut c.ui;
    let inside = |r: (i32, i32, i32, i32)| x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3;
    if inside(ui.r_preview) {
        // v0.7: Ctrl+колесо — масштаб (зум), просто колесо — прокрутка.
        if crate::win::ctrl_down() && ui.pv.is_some() {
            let page = ui.pv_page;
            let (ptw, _) = ui.pv.as_ref().unwrap().media_pt(page);
            let fit = ((ui.r_preview.2 - 16) as f64 / ptw).max(0.1);
            let cur = if ui.pv_zoom > 0.0 { ui.pv_zoom } else { fit };
            let next = (cur * if delta > 0 { 1.15 } else { 1.0 / 1.15 }).clamp(0.25, 8.0);
            ui.pv_zoom = next;
            return;
        }
        if let Some(pv) = ui.pv.as_mut() {
            pv.scroll(delta as f64 * 80.0);
        }
        return;
    }
    if inside(ui.r_tree) {
        let max = (ui.tree.len() as i32 * 22 - (ui.r_tree.3 - 40)).max(0);
        ui.scroll_tree = (ui.scroll_tree - delta * 44).clamp(0, max);
        return;
    }
    if inside(ui.r_results) {
        let max = (ui.results.len() as i32 * 24 - (ui.r_results.3 - 40)).max(0);
        ui.scroll_results = (ui.scroll_results - delta * 44).clamp(0, max);
    }
}

/// Курсор-рука: точка (x,y) над кликабельным элементом
/// строки дерева/результатов, кнопки листания) — для WM_MOUSEMOVE (v0.6).
pub fn hit_clickable(ui: &UiState, x: i32, y: i32) -> bool {
    let inside = |r: (i32, i32, i32, i32)| x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3;
    for r in [ui.btn_mode_tree, ui.btn_mode_graph, ui.btn_scan, ui.btn_index, ui.r_search] {
        if inside(r) {
            return true;
        }
    }
    if inside(ui.r_tree) {
        if ui.mode == Mode::Graph {
            return ui.graph_nodes.iter().any(|&(_, nx, ny, nw, nh)| x >= nx && x < nx + nw && y >= ny && y < ny + nh);
        }
        let idx = ((y - ui.r_tree.1 - 34 + ui.scroll_tree) / 22) as isize;
        if idx >= 0 && (idx as usize) < ui.tree.len() {
            return true;
        }
    }
    if inside(ui.r_results) {
        let idx = ((y - ui.r_results.1 - 34 + ui.scroll_results) / 24) as isize;
        if idx >= 0 && (idx as usize) < ui.results.len() {
            return true;
        }
    }
    if inside(ui.pv_btn_prev) || inside(ui.pv_btn_next) {
        return true;
    }
    false
}

pub fn on_char(c: &mut Ctx, ch: u32) {
    if c.ui.focus != Focus::Search {
        return;
    }
    let ui = &mut c.ui;
    match ch {
        0x08 => {
            let mut b = ui.caret.saturating_sub(1);
            while b > 0 && !ui.query.is_char_boundary(b) {
                b -= 1;
            }
            ui.query.replace_range(b..ui.caret, "");
            ui.caret = b;
        }
        0x0D => run_search(ui),
        0x1B => {}
        ch if ch >= 0x20 => {
            if let Some(sch) = char::from_u32(ch) {
                let mut buf = [0u8; 4];
                let s = sch.encode_utf8(&mut buf);
                ui.query.insert_str(ui.caret, s);
                ui.caret += s.len();
            }
        }
        _ => {}
    }
}

/// Граница предыдущего UTF-8 символа (для ← и Backspace).
fn prev_boundary(s: &str, mut b: usize) -> usize {
    b = b.min(s.len());
    if b == 0 { return 0; }
    b -= 1;
    while b > 0 && !s.is_char_boundary(b) { b -= 1; }
    b
}

/// Граница следующего UTF-8 символа (для → и Delete).
fn next_boundary(s: &str, mut b: usize) -> usize {
    b = b.min(s.len());
    if b >= s.len() { return s.len(); }
    b += 1;
    while b < s.len() && !s.is_char_boundary(b) { b += 1; }
    b
}

pub fn on_key(c: &mut Ctx, vk: WPARAM) {
    let ui = &mut c.ui;
    // Ctrl+F — фокус в поле поиска (обещано статусной строкой, v0.6).
    if vk == 0x46 && crate::win::ctrl_down() {
        ui.focus = Focus::Search;
        ui.caret = ui.query.len();
        return;
    }
    if ui.focus == Focus::Search {
        match vk {
            VK_LEFT => { ui.caret = prev_boundary(&ui.query, ui.caret); return; }
            VK_RIGHT => { ui.caret = next_boundary(&ui.query, ui.caret); return; }
            VK_HOME => { ui.caret = 0; return; }
            VK_END => { ui.caret = ui.query.len(); return; }
            VK_DELETE => {
                if ui.caret < ui.query.len() {
                    let b = next_boundary(&ui.query, ui.caret);
                    ui.query.replace_range(ui.caret..b, "");
                }
                return;
            }
            _ => {}
        }
    }
    match vk {
        VK_RETURN => {} // Enter в поле идёт через WM_CHAR (0x0D) — без двойного поиска
        VK_ESCAPE => {
            // v0.6: Esc больше НЕ закрывает приложение: снимает фокус/чистит поле.
            if ui.focus == Focus::Search {
                ui.focus = Focus::None;
            } else if !ui.query.is_empty() {
                ui.query.clear();
                ui.caret = 0;
            }
        }
        VK_PRIOR | VK_NEXT => {
            if let Some(pv) = ui.pv.as_mut() {
                pv.page_step(if vk == VK_NEXT { 1 } else { -1 });
            }
        }
        VK_UP | VK_DOWN if ui.focus != Focus::Search => {
            let list_len = if ui.mode == Mode::Tree { ui.tree.len() } else { ui.results.len() };
            if list_len == 0 {
                return;
            }
            let cur = ui.selected.map(|s| {
                if ui.mode == Mode::Tree {
                    ui.tree.iter().position(|t| matches!(t, TreeItem::File { doc_id, .. } if *doc_id == s)).unwrap_or(0)
                } else {
                    ui.results.iter().position(|r| r.0 == s).unwrap_or(0)
                }
            }).unwrap_or(0);
            let next = if vk == VK_DOWN { (cur + 1).min(list_len - 1) } else { cur.saturating_sub(1) };
            if ui.mode == Mode::Tree {
                if let TreeItem::File { doc_id, .. } = &ui.tree[next] {
                    ui.selected = Some(*doc_id);
                    load_preview(ui, *doc_id);
                }
            } else {
                ui.selected = Some(ui.results[next].0);
                load_preview(ui, ui.results[next].0);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- действия

pub fn run_search(ui: &mut UiState) {
    let q = ui.query.clone();
    if q.trim().is_empty() {
        return;
    }
    ui.scroll_results = 0;
    // v0.6: индекс грузится один раз в память (раньше Bm25::load с диска на каждый Enter).
    if ui.index.is_none() {
        let idx_path = ui.db.join("index.pdfcat");
        ui.index = Bm25::load(idx_path.to_str().unwrap_or("index.pdfcat")).ok();
    }
    if let Some(idx) = ui.index.as_ref() {
        let t0 = std::time::Instant::now();
        ui.results = idx.search(&q, 100).into_iter().map(|h| (h.doc_id, h.score)).collect();
        let us = t0.elapsed().as_micros();
        ui.set_status(&format!("BM25 «{}»: {} результатов · {} мкс", q, ui.results.len(), us));
        if let Some(first) = ui.results.first() {
            ui.selected = Some(first.0);
            load_preview(ui, first.0);
        }
        return;
    }
    // Fallback: по имени
    let ql = q.to_lowercase();
    ui.results.clear();
    for id in 0..ui.catalog.entries.len() as u32 {
        let name = ui.catalog.entry_name(id).to_lowercase();
        if name.contains(&ql) {
            ui.results.push((id, 1.0));
        }
    }
    ui.set_status(&format!("по имени «{}»: {} результатов (текстовый — после index)", q, ui.results.len()));
}

fn show_dir_files(ui: &mut UiState, dir_id: u32) {
    ui.results.clear();
    for id in 0..ui.catalog.entries.len() as u32 {
        if ui.catalog.entries.parent[id as usize] == dir_id {
            ui.results.push((id, 0.0));
        }
    }
    let (o, l) = ui.catalog.dirs.path[dir_id as usize];
    let name = ui.catalog.arena.get(o, l).to_string();
    ui.set_status(&format!("каталог «{}»: {} PDF", name, ui.results.len()));
}

pub(crate) fn load_preview(ui: &mut UiState, doc_id: u32) {
    if ui.selected == Some(doc_id) && ui.pv.is_some() {
        return;
    }
    let path = ui.catalog.entry_path(doc_id).to_string();
    match crate::render_pdf::PdfRender::open(&path) {
        Ok(r) => {
            ui.pv = Some(r);
            ui.pv_page = 0;
            ui.pv_zoom = 0.0; // по ширине
            ui.pv_offx = 0.0;
            ui.pv_offy = 0.0;
            ui.selected = Some(doc_id);
        }
        Err(e) => {
            ui.pv = None;
            ui.selected = Some(doc_id);
            ui.set_status(&format!("превью недоступно: {e:?}"));
        }
    }
}

pub fn do_scan(c: &mut Ctx, root: String) {
    let db = c.ui.db.clone();
    let worker = std::sync::Arc::new(Worker {
        progress: std::sync::Mutex::new(format!("сканирую {root} …")),
        done: std::sync::atomic::AtomicBool::new(false),
        root: root.clone(),
    });
    c.worker = Some(std::sync::Arc::clone(&worker));
    let w = std::sync::Arc::clone(&worker);
    std::thread::spawn(move || {
        match crate::pipeline::scan_catalog(&root, &db, 16, &w.progress) {
            Ok(st) => {
                if let Ok(mut g) = w.progress.lock() {
                    *g = format!(
                        "готово: {} каталогов, {} PDF, {} ошибок · скан {} мс · индекс {} мс",
                        st.dirs, st.pdfs, st.errors, st.scan_ms, st.index_ms
                    );
                }
            }
            Err(e) => {
                if let Ok(mut g) = w.progress.lock() {
                    *g = format!("ошибка: {e}");
                }
            }
        }
        w.done.store(true, Ordering::Relaxed);
    });
}

pub fn do_index(c: &mut Ctx) {
    let db = c.ui.db.clone();
    let worker = std::sync::Arc::new(Worker {
        progress: std::sync::Mutex::new("индексирую…".into()),
        done: std::sync::atomic::AtomicBool::new(false),
        root: String::from("index"),
    });
    c.worker = Some(std::sync::Arc::clone(&worker));
    let w = std::sync::Arc::clone(&worker);
    std::thread::spawn(move || {
        match crate::pipeline::index_catalog(&db, 8, &w.progress) {
            Ok(st) => {
                if let Ok(mut g) = w.progress.lock() {
                    *g = format!(
                        "индексация: {} PDF, {} ошибок, {} терминов, {} токенов, {} мс",
                        st.pdfs, st.errors, st.terms, st.tokens, st.index_ms
                    );
                }
            }
            Err(e) => {
                if let Ok(mut g) = w.progress.lock() {
                    *g = format!("индексация не удалась: {e}");
                }
            }
        }
        w.done.store(true, std::sync::atomic::Ordering::Relaxed);
    });
}

extern "system" {
    fn SetCursor(cursor: isize) -> isize;
}

// ---------------------------------------------------------------- отрисовка

/// Прямая запись пикселей в DIB (BGRA, top-down). hex = 0xRRGGBB.
fn fill(ctx: &Ctx, x: i32, y: i32, w: i32, h: i32, hex: u32) {
    unsafe {
        let bits = ctx.bits;
        if bits.is_null() || w <= 0 || h <= 0 || x < 0 || y < 0 {
            return;
        }
        let x = x.min(ctx.w - 1);
        let y = y.min(ctx.h - 1);
        let w = w.min(ctx.w - x);
        let h = h.min(ctx.h - y);
        let pix = ((hex & 0xFF) << 16) | (hex & 0xFF00) | ((hex >> 16) & 0xFF);
        for row in 0..h {
            let off = ((y + row) as usize) * (ctx.w as usize) + x as usize;
            let line = std::slice::from_raw_parts_mut(bits.add(off), w as usize);
            line.fill(pix);
        }
    }
}

fn text(ctx: &Ctx, x: i32, y: i32, s: &str, size: u8, weight: i32, hex: u32) -> i32 {
    unsafe {
        let f = match size {
            13 => ctx.fonts.h13,
            15 => ctx.fonts.h15,
            18 => ctx.fonts.h18,
            _ => ctx.fonts.h24,
        };
        SelectObject(ctx.mem_dc, f);
        SetTextColor(ctx.mem_dc, colorref(hex));
        SetBkMode(ctx.mem_dc, TRANSPARENT_BK);
        let w = utf8_to_wide(s);
        TextOutW(ctx.mem_dc, x, y, w.as_ptr(), (w.len() - 1) as i32);
        let mut sz = Point { x: 0, y: 0 };
        GetTextExtentPoint32W(ctx.mem_dc, w.as_ptr(), (w.len() - 1) as i32, &mut sz);
        sz.x
    }
}

fn tile(ctx: &Ctx, t: &Tile) {
    fill(ctx, t.x, t.y, t.w, t.h, TILE);
    fill(ctx, t.x, t.y, t.w, 1, BORDER);
    fill(ctx, t.x, t.y + t.h - 1, t.w, 1, BORDER);
    fill(ctx, t.x, t.y, 1, t.h, BORDER);
    fill(ctx, t.x + t.w - 1, t.y, 1, t.h, BORDER);
    text(ctx, t.x + 14, t.y + 10, t.title, 13, FW_SEMIBOLD, MUTED);
}

fn button(ctx: &Ctx, r: (i32, i32, i32, i32), label: &str, active: bool, text_hex: u32) {
    let (x, y, w, h) = r;
    fill(ctx, x, y, w, h, if active { ACCENT } else { TILE });
    fill(ctx, x, y, 1, h, BORDER);
    text(ctx, x + 10, y + 7, label, 15, FW_SEMIBOLD, text_hex);
}

/// Тонкий индикатор прокрутки у правого края плитки (v0.7).
/// `top_off` — высота заголовка, `content_h` — полная высота контента, `view_h` — видимая.
fn scrollbar(ctx: &Ctx, r: (i32, i32, i32, i32), top_off: i32, content_h: i32, view_h: i32, scroll: i32) {
    if content_h <= view_h || view_h <= 0 {
        return;
    }
    let (x, y, w, h) = r;
    let track_y = y + top_off;
    let track_h = h - top_off - 8;
    if track_h <= 8 {
        return;
    }
    let bar_h = ((track_h as f64) * (view_h as f64 / content_h as f64)).max(16.0) as i32;
    let max_scroll = (content_h - view_h).max(1);
    let pos = ((scroll.clamp(0, max_scroll) as f64 / max_scroll as f64) * (track_h - bar_h).max(0) as f64) as i32;
    fill(ctx, x + w - 8, track_y, 2, track_h, TILE);
    fill(ctx, x + w - 9, track_y + pos, 4, bar_h.min(track_h), 0x3A4356);
}

pub fn draw_frame(ctx: &mut Ctx) {
    // Фоновый воркер закончил — перезагрузить каталог и индекс из БД
    if ctx.ui.reload_requested {
        ctx.ui.reload_requested = false;
        let db = ctx.ui.db.clone();
        if let Ok(c) = Catalog::load(db.join("catalog.pdfcat").to_str().unwrap_or("")) {
            ctx.ui.catalog = c;
            ctx.ui.rebuild_tree();
        }
        ctx.ui.index = None; // индекс мог перестроиться — перечитаем лениво
        ctx.ui.index_loaded = ctx.ui.db.join("index.pdfcat").exists();
        ctx.ui.graph_dirs = None;
        ctx.ui.graph_files = None;
    }
    let w = ctx.w;
    let h = ctx.h;
    fill(ctx, 0, 0, w, h, BG);
    fill(ctx, 0, 0, w, HEADER_H, BG);
    text(ctx, 16, 14, "pdfcat", 24, FW_BOLD, ACCENT);
    text(ctx, 128, 26, "только чтение диска", 13, FW_NORMAL, MUTED);

    let body_top = HEADER_H;
    let body_h = h - HEADER_H - STATUS_H;
    let sb_w = 340;
    let main_w = (w - 16 - sb_w - 8).max(300);

    // ---- Кнопки заголовка
    let bh = 32;
    let by = (HEADER_H - bh) / 2;
    let mut bx = w - 8;
    let (sw, _) = measure_btn("Сканировать…", 15);
    bx -= sw + 24;
    ctx.ui.btn_scan = (bx, by, sw + 24, bh);
    // слева — «Индексировать» (параллельная индексация текста по уже просканированному каталогу)
    let (iw, _) = measure_btn("Индексировать", 15);
    let ix = bx - (iw + 24) - 8;
    ctx.ui.btn_index = (ix, by, iw + 24, bh);
    fill(ctx, ix, by, iw + 24, bh, TILE);
    fill(ctx, ix, by, 1, bh, BORDER);
    text(ctx, ix + 12, by + 7, "Индексировать", 15, FW_SEMIBOLD, ACCENT);
    fill(ctx, bx, by, sw + 24, bh, TILE);
    fill(ctx, bx, by, 1, bh, BORDER);
    text(ctx, bx + 12, by + 7, "Сканировать…", 15, FW_SEMIBOLD, ACCENT);

    let (tw1, _) = measure_btn("Дерево", 15);
    bx -= tw1 + 20 + 8;
    ctx.ui.btn_mode_graph = (bx, by, tw1 + 20, bh);
    button(ctx, ctx.ui.btn_mode_graph, "Граф", ctx.ui.mode == Mode::Graph, if ctx.ui.mode == Mode::Graph { 0x06202B } else { TEXT });
    let (tw2, _) = measure_btn("Дерево", 15);
    bx -= tw2 + 20 + 8;
    ctx.ui.btn_mode_tree = (bx, by, tw2 + 20, bh);
    button(ctx, ctx.ui.btn_mode_tree, "Дерево", ctx.ui.mode == Mode::Tree, if ctx.ui.mode == Mode::Tree { 0x06202B } else { TEXT });

    // ---- Геометрия: превью — основа экрана, каталог/результаты — сайдбар
    let r_preview = Tile { x: 8, y: body_top, w: main_w, h: body_h, title: "Превью PDF" };
    let sb_x = 8 + main_w + 8;
    let r_search = Tile { x: sb_x, y: body_top, w: sb_w, h: 72, title: "Поиск" };
    let results_h = ((body_h - 72 - 160 - 24) * 2 / 5).max(120);
    let r_results = Tile { x: sb_x, y: body_top + 72, w: sb_w, h: results_h, title: "Результаты" };
    let cat_h = (body_h - 72 - results_h - 160 - 24).max(120);
    let r_tree = Tile { x: sb_x, y: body_top + 72 + results_h + 8, w: sb_w, h: cat_h, title: "Каталог" };
    let r_stats = Tile { x: sb_x, y: body_top + body_h - 168, w: sb_w, h: 160, title: "Статистика" };

    // ---- Превью (главная область)
    tile(ctx, &r_preview);
    ctx.ui.r_preview = r_preview.xywh();
    {
        let (x, y, wid, hei) = r_preview.xywh();
        // Кнопки навигации страниц
        let by = y + 30;
        let b_prev = (x + wid - 150, by, 32, 26);
        let b_next = (x + wid - 110, by, 32, 26);
        ctx.ui.pv_btn_prev = b_prev;
        ctx.ui.pv_btn_next = b_next;
        fill(ctx, b_prev.0, b_prev.1, b_prev.2, b_prev.3, TILE);
        fill(ctx, b_next.0, b_next.1, b_next.2, b_next.3, TILE);
        text(ctx, b_prev.0 + 11, b_prev.1 + 4, "◀", 15, FW_SEMIBOLD, TEXT);
        text(ctx, b_next.0 + 11, b_next.1 + 4, "▶", 15, FW_SEMIBOLD, TEXT);
        let page_lbl = if ctx.ui.pv_zoom > 0.0 {
            format!(
                "{}/{} · {:.0}%",
                ctx.ui.pv_page + 1,
                ctx.ui.pv.as_ref().map(|p| p.pages()).unwrap_or(0),
                ctx.ui.pv_zoom * 100.0
            )
        } else {
            format!("{}/{}", ctx.ui.pv_page + 1, ctx.ui.pv.as_ref().map(|p| p.pages()).unwrap_or(0))
        };
        text(ctx, x + wid - 96, by + 5, &page_lbl, 15, FW_SEMIBOLD, MUTED);
        let pv_offx = ctx.ui.pv_offx;
        let mut pv_offy = ctx.ui.pv_offy;
        let pv_zoom = ctx.ui.pv_zoom;
        let pv_page = ctx.ui.pv_page;
        let mut pv = ctx.ui.pv.take();
        match pv.as_mut() {
            None => {
                text(ctx, x + 20, y + 90, "выберите PDF в «Каталоге» или «Результатах»", 13, FW_NORMAL, MUTED);
                text(ctx, x + 20, y + 112, "или нажмите «Сканировать…»", 13, FW_NORMAL, MUTED);
            }
            Some(pv) => {
                let cx = x + 8;
                let cy = y + 62;
                let cw = wid - 16;
                let ch = hei - 72;
                let (ptw, pth) = pv.media_pt(pv_page);
                let zoom = if pv_zoom > 0.0 { pv_zoom } else { (cw as f64 - 16.0) / ptw };
                // v0.6: страница рендерится один раз в DIB-кэш; перерисовки окна
                // (каретка, статус, скролл списков) блитят готовый растр вместо
                // повторной растеризации (раньше — рендер на каждый WM_PAINT).
                let doc_key = ctx.ui.selected.unwrap_or(u32::MAX);
                let (need_new, need_recreate) = match ctx.pv_cache.as_ref() {
                    None => (true, true),
                    Some(c) => (
                        !c.key_matches(doc_key, pv_page, zoom, pv_offx, pv_offy, cw, ch),
                        c.w != cw || c.h != ch,
                    ),
                };
                if need_new {
                    if need_recreate {
                        if let Some(c) = ctx.pv_cache.take() {
                            unsafe {
                                SelectObject(c.dc, c.old);
                                DeleteObject(c.bmp);
                                DeleteDC(c.dc);
                            }
                        }
                        ctx.pv_cache = unsafe { PageCache::new(cw, ch) };
                    }
                    if let Some(c) = ctx.pv_cache.as_mut() {
                        unsafe { c.clear(0x3A3F4B); }
                        pv.render_page_into(c.dc, (0, 0, cw, ch), pv_page, zoom, pv_offx, pv_offy);
                        c.set_key(doc_key, pv_page, zoom, pv_offx, pv_offy);
                    }
                }
                if let Some(c) = ctx.pv_cache.as_ref() {
                    unsafe {
                        BitBlt(ctx.mem_dc, cx, cy, cw, ch, c.dc, 0, 0, SRCCOPY);
                    }
                }
                let content_h = pth * zoom;
                if content_h > ch as f64 {
                    pv_offy = pv_offy.clamp(0.0, content_h - ch as f64);
                } else {
                    pv_offy = 0.0;
                }
            }
        }
        ctx.ui.pv = pv;
        ctx.ui.pv_offy = pv_offy;
    }

    // ---- Сайдбар: поиск
    tile(ctx, &r_search);
    ctx.ui.r_search = r_search.xywh();
    {
        let (sx, sy, sw2, sh) = r_search.xywh();
        let ih = 32;
        fill(ctx, sx + 12, sy + 30, sw2 - 24, ih, HOVER);
        fill(ctx, sx + 12, sy + 30, 1, ih, BORDER);
        fill(ctx, sx + sw2 - 13, sy + 30, 1, ih, BORDER);
        let q = ctx.ui.query.clone();
        let cx = text(ctx, sx + 20, sy + 34, &q, 15, FW_NORMAL, TEXT);
        if q.is_empty() {
            text(ctx, sx + 20, sy + 34, "поиск по имени и тексту — Enter…", 15, FW_NORMAL, 0x5B6878);
        }
        if ctx.ui.focus == Focus::Search && ctx.caret_visible {
            fill(ctx, sx + 20 + cx, sy + 34, 2, 18, ACCENT);
        }
    }

    // ---- Сайдбар: результаты
    tile(ctx, &r_results);
    ctx.ui.r_results = r_results.xywh();
    {
        let (x, y, wid, hei) = r_results.xywh();
        let row_h = 24;
        let list_top = y + 30;
        let max_rows = ((hei - 40) / row_h + 1) as i32;
        let base = (ctx.ui.scroll_results / row_h) as usize;
        let count = ctx.ui.results.len();
        for (i, &(doc, score)) in ctx.ui.results.iter().enumerate().skip(base).take(max_rows as usize) {
            let cy = list_top + (i as i32) * row_h - ctx.ui.scroll_results;
            if cy < list_top - row_h || cy > y + hei - 8 {
                continue;
            }
            let selected = ctx.ui.selected == Some(doc);
            if selected {
                fill(ctx, x + 8, cy - 2, wid - 16, row_h, HOVER);
            }
            let name = ctx.ui.catalog.entry_name(doc).to_string();
            let cut: String = name.chars().take(30).collect();
            text(ctx, x + 14, cy, &cut, 13, FW_SEMIBOLD, if selected { ACCENT } else { TEXT });
        }
        if count == 0 {
            text(ctx, x + 14, list_top + 6, "пусто", 13, FW_NORMAL, MUTED);
        }
        scrollbar(
            ctx,
            (x, y, wid, hei),
            30,
            ctx.ui.results.len() as i32 * 24,
            (max_rows - 1).max(1) * 24,
            ctx.ui.scroll_results,
        );
    }

    // ---- Сайдбар: каталог
    tile(ctx, &r_tree);
    ctx.ui.r_tree = r_tree.xywh();
    match ctx.ui.mode {
        Mode::Tree => draw_tree(ctx, &r_tree),
        Mode::Graph => draw_graph(ctx, &r_tree),
    }
    {
        let (tx2, ty2, tw2, th2) = r_tree.xywh();
        let content_h = if ctx.ui.mode == Mode::Tree {
            34 + ctx.ui.tree.len() as i32 * 22
        } else {
            50 + 25 * 62
        };
        let _ = ty2;
        scrollbar(ctx, (tx2, ty2, tw2, th2), 34, content_h, th2 - 40, ctx.ui.scroll_tree);
    }

    // ---- Сайдбар: статистика
    tile(ctx, &r_stats);
    ctx.ui.r_stats = r_stats.xywh();
    {
        let (x, y, _, _) = r_stats.xywh();
        let lines = [
            format!("каталогов   {}", ctx.ui.stats.dirs),
            format!("записей PDF {}", ctx.ui.stats.files),
            format!("ошибок      {}", ctx.ui.stats.errors),
            format!("индекс      {}", if ctx.ui.index_loaded { "есть" } else { "нет" }),
        ];
        let mut cy = y + 36;
        for l in &lines {
            text(ctx, x + 14, cy, l, 13, FW_NORMAL, MUTED);
            cy += 24;
        }
    }

    // ---- Статусная строка
    fill(ctx, 0, h - STATUS_H, w, STATUS_H, BG);
    fill(ctx, 0, h - STATUS_H, w, 1, BORDER);
    text(ctx, 16, h - STATUS_H + 6, &ctx.ui.status, 13, FW_NORMAL, MUTED);
}

fn measure_btn(s: &str, size: u8) -> (i32, i32) {
    let w = (s.chars().count() as i32) * ((size as i32) * 3 / 5) + 4;
    (w, size as i32)
}

trait Xywh {
    fn xywh(&self) -> (i32, i32, i32, i32);
}

impl Xywh for Tile {
    fn xywh(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.w, self.h)
    }
}

impl Xywh for (i32, i32, i32, i32) {
    fn xywh(&self) -> (i32, i32, i32, i32) {
        *self
    }
}

fn wrap(s: &str, max_w: i32, size: u8) -> Vec<String> {
    if s.is_empty() {
        return vec![String::new()];
    }
    let char_w = (size as i32) * 3 / 5;
    let per_line = (max_w / char_w).max(8) as usize;
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in s.split(' ') {
        if cur.chars().count() + word.chars().count() + 1 > per_line {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            if word.chars().count() > per_line {
                let mut k = word;
                while k.chars().count() > per_line {
                    let head: String = k.chars().take(per_line).collect();
                    out.push(head.clone());
                    k = &k[head.len()..];
                }
                cur = k.to_string();
            } else {
                cur = word.to_string();
            }
        } else {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
    }
    out.push(cur);
    out
}

fn draw_tree(ctx: &mut Ctx, t: &Tile) {
    let row_h = 22;
    let list_top = t.y + 34;
    let max_rows = ((t.h - 44) / row_h + 1) as i32;
    let base = (ctx.ui.scroll_tree / row_h) as usize;
    for (i, item) in ctx.ui.tree.iter().enumerate().skip(base).take(max_rows as usize) {
        let cy = list_top + (i as i32) * row_h - ctx.ui.scroll_tree;
        if cy < list_top - row_h || cy > t.y + t.h - 6 {
            continue;
        }
        match item {
            TreeItem::Dir { depth, name, .. } => {
                let x = t.x + 14 + (*depth as i32) * 16;
                let cut: String = name.chars().take((t.w as usize) / 6).collect();
                text(ctx, x, cy, &cut, 13, FW_SEMIBOLD, MUTED);
            }
            TreeItem::File { doc_id, depth, name } => {
                let x = t.x + 20 + (*depth as i32) * 16;
                let selected = ctx.ui.selected == Some(*doc_id);
                if selected {
                    fill(ctx, t.x + 8, cy - 2, t.w - 16, row_h, HOVER);
                }
                let cut: String = name.chars().take((t.w as usize) / 6 - 2).collect();
                text(ctx, x, cy, &cut, 13, FW_NORMAL, if selected { ACCENT } else { TEXT });
            }
        }
    }
}

fn draw_graph(ctx: &mut Ctx, t: &Tile) {
    // Слоистый граф: уровень = глубина каталога; PDF — точки под узлом каталога.
    let root = ctx.ui.catalog.root;
    if root == ROOT_SENTINEL {
        text(ctx, t.x + 20, t.y + 60, "каталог пуст — нажмите «Сканировать…»", 13, FW_NORMAL, MUTED);
        return;
    }
    // v0.6: структура графа кэшируется. Раньше на КАЖДЫЙ кадр строилась карта
    // уровней и для каждого узла сканировались все записи — O(N²) на больших каталогах.
    if ctx.ui.graph_dirs.is_none() {
        let n_dirs = ctx.ui.catalog.dirs.len() as u32;
        let mut by_parent: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
        for d in 0..n_dirs {
            let p = ctx.ui.catalog.dirs.parent[d as usize];
            by_parent.entry(p).or_default().push(d);
        }
        for v in by_parent.values_mut() {
            v.sort_by(|a, b| {
                let (oa, la) = ctx.ui.catalog.dirs.path[*a as usize];
                let (ob, lb) = ctx.ui.catalog.dirs.path[*b as usize];
                ctx.ui.catalog.arena.get(oa, la).cmp(ctx.ui.catalog.arena.get(ob, lb))
            });
        }
        let mut files: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
        for e in 0..ctx.ui.catalog.entries.len() as u32 {
            let p = ctx.ui.catalog.entries.parent[e as usize];
            let v = files.entry(p).or_default();
            if v.len() < 8 {
                v.push(e);
            }
        }
        ctx.ui.graph_dirs = Some(by_parent);
        ctx.ui.graph_files = Some(files);
    }
    ctx.ui.graph_nodes.clear();
    let mut cy = t.y + 50 - ctx.ui.scroll_tree;
    let mut frontier: Vec<(u32, i32)> = vec![(root, t.x + t.w / 2)];
    let mut depth = 0u32;
    while !frontier.is_empty() && cy < t.y + t.h {
        let mut next: Vec<(u32, i32)> = Vec::new();
        for &(d, px) in &frontier {
            let kids: Vec<u32> = ctx
                .ui
                .graph_dirs
                .as_ref()
                .and_then(|m| m.get(&d))
                .cloned()
                .unwrap_or_default();
            let n = kids.len().max(1) as i32;
            let spread = (t.w - 80).min(140 * n);
            for (i, kd) in kids.iter().enumerate() {
                next.push((*kd, px - spread / 2 + (spread / n) * i as i32 + spread / (2 * n)));
            }
        }
        // линии к детям (до узлов, чтобы узлы лежали сверху)
        for &(kd, kx) in &next {
            let parent = ctx.ui.catalog.dirs.parent[kd as usize];
            if let Some(&(_, ppx)) = frontier.iter().find(|&&(pd, _)| pd == parent) {
                let y0 = cy + 26;
                let y1 = cy + 62;
                let mid = y0 + (y1 - y0) / 2;
                let (minx, maxx) = (ppx.min(kx), ppx.max(kx));
                fill(ctx, ppx - 1, y0, 2, mid - y0, BORDER);
                fill(ctx, minx, mid, (maxx - minx).max(2), 2, BORDER);
                fill(ctx, kx - 1, mid, 2, y1 - mid, BORDER);
            }
        }
        for &(d, px) in &frontier {
            // PDF каталога — точки в ряду под узлом (до 8), из кэша
            let fids: Vec<u32> = ctx
                .ui
                .graph_files
                .as_ref()
                .and_then(|m| m.get(&d))
                .cloned()
                .unwrap_or_default();
            for (dots, id) in fids.iter().enumerate() {
                let selected = ctx.ui.selected == Some(*id);
                let dot_x = px - 8 * 5 + dots as i32 * 12;
                fill(ctx, dot_x, cy + 34, 8, 8, if selected { ACCENT } else { OK });
            }
            let (o, l) = ctx.ui.catalog.dirs.path[d as usize];
            let name = leaf(ctx.ui.catalog.arena.get(o, l));
            let label: String = name.chars().take(24).collect();
            let w_name = text_w(&label, 13) + 16;
            let is_root = d == root;
            fill(ctx, px - w_name / 2, cy, w_name, 26, if is_root { HOVER } else { TILE });
            fill(ctx, px - w_name / 2, cy, w_name, 1, BORDER);
            fill(ctx, px - w_name / 2, cy + 25, w_name, 1, BORDER);
            text(ctx, px - w_name / 2 + 8, cy + 5, &label, 13, FW_SEMIBOLD, if is_root { ACCENT } else { TEXT });
            ctx.ui.graph_nodes.push((d, px - w_name / 2, cy, w_name, 26));
        }
        frontier = next;
        cy += 62;
        depth += 1;
        if depth > 24 {
            break;
        }
    }
}
fn text_w(s: &str, size: u8) -> i32 {
    (s.chars().count() as i32) * ((size as i32) * 3 / 5)
}


#[cfg(test)]
mod tree_tests {
    use super::*;
    use crate::domain::Catalog;

    /// Дерево: порядок по именам (каталог → файлы → дети), глубины.
    #[test]
    fn tree_items_orders_by_name_and_depth() {
        let mut c = Catalog::new();
        let root = c.add_dir("Z:\\base", ROOT_SENTINEL).unwrap();
        let b = c.add_dir("Z:\\base\\b", root).unwrap();
        let a = c.add_dir("Z:\\base\\a", root).unwrap();
        c.add_entry("z.pdf", "Z:\\base\\b\\z.pdf", 1, 1, b).unwrap();
        c.add_entry("y.pdf", "Z:\\base\\a\\y.pdf", 1, 1, a).unwrap();
        c.add_entry("x.pdf", "Z:\\base\\a\\x.pdf", 1, 1, a).unwrap();
        let items = tree_items(&c);
        let flat: Vec<String> = items
            .iter()
            .map(|it| match it {
                TreeItem::Dir { name, depth, .. } => format!("D({depth}){name}"),
                TreeItem::File { name, depth, .. } => format!("F({depth}){name}"),
            })
            .collect();
        assert_eq!(
            flat,
            vec![
                "D(0)Z:\\base",
                "D(1)a", "F(2)x.pdf", "F(2)y.pdf",
                "D(1)b", "F(2)z.pdf"
            ]
        );
    }

    /// Большой каталог: 20k каталогов + 60k файлов — линейно-логарифмическое время.
    #[test]
    fn tree_items_20k_dirs_is_fast() {
        let mut c = Catalog::new();
        let root = c.add_dir("Z:\\big", ROOT_SENTINEL).unwrap();
        let mut dirs = vec![root];
        for i in 1..20000u32 {
            let p = dirs[(i as usize * 7) % dirs.len()]; // псевдо-случайное дерево
            let d = c.add_dir(&format!("Z:\\big\\d{i}"), p).unwrap();
            dirs.push(d);
        }
        for i in 0..60000u32 {
            let p = dirs[(i as usize * 13) % dirs.len()];
            let _ = c.add_entry(&format!("f{i}.pdf"), &format!("Z:\\big\\f{i}.pdf"), 10, 1, p);
        }
        let t0 = std::time::Instant::now();
        let items = tree_items(&c);
        let ms = t0.elapsed().as_millis();
        assert_eq!(items.len(), 20000 + 60000);
        assert!(ms < 1500, "tree_items 20k+60k занял {ms} мс — O(N²) вернулся?");
    }
}
