//! Renders each screen of the patcher to a PNG file in target/gui-snapshots, so that
//! the design can be checked without opening a window. The tests need a GPU, so they
//! are ignored by default; run them with
//!
//!     cargo test -p graft-gui snapshot -- --ignored

use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::fs;

fn example_app() -> GraftApp {
    let mut app = GraftApp::demo();
    app.mode = Mode::Embedded { patch_data: Vec::new(), progress_rx: None, folder_rx: None, rollback_rx: None };
    app.title = "KanColle Kai English Patch".to_string();
    app.patch_info.description = Some(
        "Translates KanColle Kai (PS Vita, version 1.02) into English. Select your decrypted copy of the \
         game folder PCSG00684, the one that holds Media, sce_sys and eboot.bin."
            .to_string(),
    );
    app.patch_info.entry_count = 128;
    app.patch_info.patches = 128;
    app.patch_info.additions = 0;
    app.patch_info.deletions = 0;
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../graft/assets/default_icon.png")).unwrap();
    app.icon = Some(egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba));
    app.folder = Some(example_folder());
    app
}

fn example_folder() -> PathBuf {
    PathBuf::from(r"D:\games\vita\kancolle\PCSG00684")
}

fn example_log(lines: usize) -> Vec<String> {
    let mut log = vec!["[Applying]".to_string()];
    for i in 0..lines {
        push_file_line(&mut log, i, 128, ProgressAction::Patching, &format!("Media/sharedassets{}.assets", i + 1));
    }
    log
}

/// Windows at 133% scaling, where window sizes in points don't come out as whole pixels
const PIXELS_PER_POINT: f32 = 4.0 / 3.0;

fn save_snapshot(name: &str, app: GraftApp) {
    save_snapshot_after(name, app, egui::Theme::Light, |_| {});
}

fn save_snapshot_with_theme(name: &str, app: GraftApp, theme: egui::Theme) {
    save_snapshot_after(name, app, theme, |_| {});
}

/// Save a snapshot of the screen after `interact` has done something on it, such as a click
fn save_snapshot_after(name: &str, app: GraftApp, theme: egui::Theme, interact: impl FnOnce(&mut Harness<GraftApp>)) {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(WINDOW_WIDTH, 500.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .with_theme(theme)
        .wgpu()
        .build_state(
            |ctx, app: &mut GraftApp| {
                apply_style(ctx);
                app.show(ctx);
            },
            app,
        );
    harness.run_steps(4);
    interact(&mut harness);
    // Wait for animations such as a collapsing header opening
    harness.run_steps(30);
    // Size the picture like the real window, which follows the content's height
    // Round the height down to whole pixels, as the window does
    let height = (harness.state().window_height() * PIXELS_PER_POINT).floor() / PIXELS_PER_POINT;
    harness.set_size(egui::vec2(WINDOW_WIDTH, height));
    harness.run_steps(2);
    let image = harness.render().expect("rendering the snapshot failed");
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gui-snapshots");
    fs::create_dir_all(&dir).unwrap();
    image.save(dir.join(format!("{}.png", name))).unwrap();
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_searching() {
    let mut app = example_app();
    app.folder = None;
    app.folder_check = FolderCheck::Searching;
    save_snapshot("welcome-1-searching", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_not_found() {
    let mut app = example_app();
    app.folder = None;
    app.folder_check = FolderCheck::NotChosen;
    save_snapshot("welcome-2-not-found", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_checking() {
    let mut app = example_app();
    app.folder_check = FolderCheck::Checking { progress: 0.37 };
    save_snapshot("welcome-3-checking", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_ready() {
    let mut app = example_app();
    app.folder_check = FolderCheck::Ready;
    save_snapshot("welcome-4-ready", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_ready_dark() {
    let mut app = example_app();
    app.folder_check = FolderCheck::Ready;
    save_snapshot_with_theme("welcome-4-ready-dark", app, egui::Theme::Dark);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_invalid() {
    let mut app = example_app();
    app.folder_check = FolderCheck::Invalid {
        reason: "'Media/level5' differs from the original file this patch expects.".to_string(),
    };
    save_snapshot("welcome-5-invalid", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_already_patched() {
    let mut app = example_app();
    app.folder_check = FolderCheck::AlreadyPatched { modified: false };
    save_snapshot("welcome-6-already-patched", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_patched_and_modified() {
    let mut app = example_app();
    app.folder_check = FolderCheck::AlreadyPatched { modified: true };
    save_snapshot("welcome-7-patched-and-modified", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_applying() {
    let mut app = example_app();
    app.state = AppState::Applying {
        path: example_folder(),
        progress: 0.83,
        current_phase: Some(Phase::Applying),
        completed_phases: 2,
        current_operation: Some("Patching Media/resources.assets (1.2 GB)".to_string()),
        log: example_log(40),
    };
    save_snapshot("applying", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_applying_a_long_file_name() {
    let mut app = example_app();
    app.state = AppState::Applying {
        path: example_folder(),
        progress: 0.12,
        current_phase: Some(Phase::Validating),
        completed_phases: 0,
        current_operation: Some(
            "Validating Media/StreamingAssets/Xml/tables/master/mst_furniture_text_with_a_long_name.xml (88.5 KB)"
                .to_string(),
        ),
        log: example_long_log(),
    };
    save_snapshot("applying-long-name", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_success() {
    let mut app = example_app();
    app.state = AppState::Success { path: example_folder(), files_patched: 128, log: example_log(128) };
    save_snapshot("success", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_error() {
    let mut app = example_app();
    app.state = AppState::Error {
        message: "Apply failed".to_string(),
        details: Some("Apply failed for 'Media/resources.assets': failed to write patched file: Access is denied. (os error 5)".to_string()),
        log: example_log(20),
    };
    save_snapshot("error", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_rolling_back() {
    let mut app = example_app();
    app.state = AppState::RollingBack {
        path: example_folder(),
        progress: 0.55,
        current_operation: Some("Restoring Media/resources.assets".to_string()),
        log: example_log(12),
    };
    save_snapshot("rolling-back", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_rollback_warning() {
    let mut app = example_app();
    app.state = AppState::RollbackWarning {
        path: example_folder(),
        reason: "Verification failed for 'Media/level5': expected 3f2a6c0d, got 9bc1f0e2".to_string(),
    };
    save_snapshot("rollback-warning", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_rollback_complete() {
    let mut app = example_app();
    app.state = AppState::RollbackComplete { path: example_folder(), log: example_log(128) };
    save_snapshot("rollback-complete", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_long_path() {
    let mut app = example_app();
    app.folder = Some(PathBuf::from(r"D:\cpan\kancolle-vita-translation\patch_staging\player-test\PCSG00684"));
    app.folder_check = FolderCheck::Ready;
    save_snapshot("welcome-8-long-path", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_success_long_path() {
    let mut app = example_app();
    let path = PathBuf::from(r"D:\cpan\kancolle-vita-translation\patch_staging\player-test\PCSG00684");
    app.state = AppState::Success { path, files_patched: 128, log: example_log(128) };
    save_snapshot("success-long-path", app);
}

#[test]
#[ignore = "renders with the GPU"]
fn snapshot_welcome_details_open() {
    let mut app = example_app();
    app.folder_check = FolderCheck::Ready;
    save_snapshot_after("welcome-9-details-open", app, egui::Theme::Light, |harness| {
        harness.get_by_label("Details").click_accesskit();
    });
}

fn example_long_log() -> Vec<String> {
    let mut log = vec!["[Validating]".to_string()];
    let files = ["mst_bgm_season", "mst_furniture_text", "mst_mapcell_ship_name_with_a_long_tail"];
    for (i, name) in files.iter().enumerate() {
        let file = format!("Media/StreamingAssets/Xml/tables/master/{}.xml", name);
        push_file_line(&mut log, i, 128, ProgressAction::Validating, &file);
    }
    push_file_line(&mut log, 3, 128, ProgressAction::Validating, "eboot.bin");
    push_file_line(&mut log, 4, 128, ProgressAction::Validating, "sce_sys/icon0.png");
    log
}
