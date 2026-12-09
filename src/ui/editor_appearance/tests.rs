use super::*;
use crate::ui::theme::{self, AppTheme, RestoreDefaultTheme};
use eframe::egui;

/// A context in `app_theme`, with the app's visuals installed (the editor's selection and caret
/// colours are the visuals').
fn context(app_theme: AppTheme) -> egui::Context {
    let ctx = egui::Context::default();
    theme::install_offscreen(&ctx);
    theme::apply(&ctx, app_theme);
    ctx
}

/// The editor's original colours, kept independent of changes to the surrounding app.
fn before_themes(mode: AppTheme) -> Appearance {
    use SyntaxRole as R;
    let light_mode = mode == AppTheme::Light;
    let system = |dark, light| {
        let (r, g, b) = if light_mode { light } else { dark };
        Color32::from_rgb(r, g, b)
    };
    let ink = |alpha| {
        let channel = if light_mode { 0 } else { 255 };
        Color32::from_rgba_unmultiplied(channel, channel, channel, alpha)
    };
    let syntax = system((0xFF, 0x45, 0x3A), (0xFF, 0x3B, 0x30));
    let constant = system((0x63, 0xE6, 0xE2), (0x00, 0xA8, 0xA0));
    let keyword = system((0xBF, 0x5A, 0xF2), (0xAF, 0x52, 0xDE));
    let primary = system((235, 235, 240), (29, 29, 31));
    let secondary = system((152, 152, 157), (110, 110, 115));
    // Strings are green in Dark since the themes shipped; Light kept the old red.
    let string = system((0x6A, 0xAB, 0x73), (0xFF, 0x3B, 0x30));
    let mut roles = [primary; SyntaxRole::COUNT];
    for (role, color) in [
        (R::Comment, secondary),
        (R::String, string),
        (R::Escape, string),
        (R::Number, system((0xFF, 0x9F, 0x0A), (0xE8, 0x80, 0x00))),
        (R::Literal, constant),
        (
            R::BuiltinVariable,
            system((0x30, 0xD1, 0x58), (0x28, 0xA7, 0x45)),
        ),
        (R::BuiltinConstant, constant),
        (R::Namespace, system((0x40, 0xC8, 0xE0), (0x30, 0xB0, 0xC7))),
        (
            R::BuiltinFunction,
            system((0x0A, 0x84, 0xFF), (0x00, 0x7A, 0xFF)),
        ),
        (R::Keyword, keyword),
        (R::ControlKeyword, keyword),
        (R::Type, system((0x5E, 0x5C, 0xE6), (0x58, 0x56, 0xD6))),
        (R::Operator, system((0x8E, 0x8E, 0x93), (0x8E, 0x8E, 0x93))),
        (R::Directive, system((0xAC, 0x8E, 0x68), (0xA2, 0x84, 0x5E))),
        (
            R::ColorLiteral,
            system((0xFF, 0x37, 0x5F), (0xFF, 0x2D, 0x55)),
        ),
    ] {
        roles[role.index()] = color;
    }
    let selection = Color32::from_rgb(191, 82, 203);
    let warning = Color32::from_rgb(255, 214, 10);
    let mut surfaces = [Color32::TRANSPARENT; SurfaceColor::COUNT];
    for (surface, color) in [
        (
            SurfaceColor::Background,
            system((14, 19, 21), (255, 255, 255)),
        ),
        (SurfaceColor::CurrentLine, ink(15)),
        (
            SurfaceColor::Selection,
            if light_mode {
                selection.gamma_multiply(0.35)
            } else {
                selection
            },
        ),
        (
            SurfaceColor::SelectionText,
            if light_mode {
                selection
            } else {
                Color32::WHITE
            },
        ),
        (SurfaceColor::Caret, system((192, 222, 255), (0, 83, 125))),
        (SurfaceColor::BracketMatch, ink(56)),
        (
            SurfaceColor::WordHighlight,
            Color32::from_rgba_unmultiplied(63, 99, 148, 178),
        ),
        (SurfaceColor::FindMatch, theme::with_alpha(warning, 0.28)),
        (
            SurfaceColor::FindMatchActive,
            theme::with_alpha(warning, 0.6),
        ),
        (SurfaceColor::IndentGuide, ink(22)),
        (
            SurfaceColor::IndentGuideActive,
            secondary.gamma_multiply(0.6),
        ),
        (
            SurfaceColor::GutterBackground,
            system((18, 22, 25), (246, 246, 247)),
        ),
        (SurfaceColor::LineNumber, secondary),
        (SurfaceColor::LineNumberActive, secondary),
        (SurfaceColor::DiagnosticError, syntax),
        (SurfaceColor::DiagnosticWarning, warning),
        (
            SurfaceColor::PopupBackground,
            system((24, 29, 32), (236, 236, 238)),
        ),
        (
            SurfaceColor::PopupSelection,
            system((0x58, 0x62, 0x69), (0x6E, 0x6E, 0x73)),
        ),
    ] {
        surfaces[surface.index()] = color;
    }
    Appearance { roles, surfaces }
}

#[test]
fn dark_and_light_match_the_editor_before_themes() {
    for (app_theme, built_in) in [
        (AppTheme::Dark, BuiltInTheme::Dark),
        (AppTheme::Light, BuiltInTheme::Light),
    ] {
        let expected = before_themes(app_theme);
        let actual = Appearance::of(built_in);
        for role in SyntaxRole::ALL {
            assert_eq!(
                actual.role(role),
                expected.role(role),
                "{built_in:?} {role:?}"
            );
        }
        for surface in SurfaceColor::ALL {
            assert_eq!(
                actual.surface(surface),
                expected.surface(surface),
                "{built_in:?} {surface:?}"
            );
        }
    }
}

#[test]
fn the_current_appearance_follows_the_app() {
    let _restore = RestoreDefaultTheme;
    let ctx = context(AppTheme::Dark);
    assert_eq!(*current(), Appearance::of(BuiltInTheme::Dark));
    theme::apply(&ctx, AppTheme::Light);
    assert_eq!(*current(), Appearance::of(BuiltInTheme::Light));
    assert_eq!(*chrome(), *current());
}

#[test]
fn nothing_published_follows_the_app_at_the_old_font() {
    let _restore = RestorePublished;
    assert_eq!(*editor_font(), EditorFont::default());
    assert_eq!(EditorFont::default().size, 13.0);
    assert_eq!(EditorFont::default().line_height_points(), None);
}

#[test]
fn a_published_theme_and_font_are_what_the_editor_wears() {
    let _restore = RestorePublished;
    let dracula = of_built_in(BuiltInTheme::Dracula);
    let font = EditorFont {
        custom: true,
        size: 18.0,
        line_height: LineHeight::Relaxed,
    };
    publish(Some(dracula.clone()), font);
    assert!(Arc::ptr_eq(&current(), &dracula));
    assert_eq!(*editor_font(), font);
    // Chrome never follows the editor's theme.
    assert_ne!(*chrome(), *dracula);
    // Publishing no theme goes back to following the app.
    publish(None, font);
    assert_eq!(*current(), Appearance::of(BuiltInTheme::Dark));
}

#[test]
fn the_editor_font_scales_its_furniture_within_limits() {
    let at = |size| EditorFont {
        size,
        ..EditorFont::default()
    };
    assert_eq!(at(13.0).scale(), 1.0);
    assert_eq!(at(13.0).chrome_scale(), 1.0);
    assert_eq!(at(32.0).chrome_scale(), 1.5);
    assert_eq!(at(9.0).chrome_scale(), 0.9);
    assert!(at(32.0).scale() > 2.0);
    assert_eq!(
        EditorFont {
            size: 20.0,
            line_height: LineHeight::Relaxed,
            custom: false
        }
        .line_height_points(),
        Some(30.0)
    );
}

#[test]
fn a_font_the_context_never_loaded_falls_back_to_monospace() {
    let ctx = egui::Context::default();
    // Fonts exist once a frame has run, as they always have where the editor draws.
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .textures_delta
        .clear();
    let font = EditorFont {
        custom: true,
        ..EditorFont::default()
    };
    assert_eq!(font.code(&ctx).family, FontFamily::Monospace);
    assert_eq!(font.at(&ctx, 20.0).size, 20.0);
}

#[test]
fn dracula_paints_its_palette() {
    let dracula = Appearance::of(BuiltInTheme::Dracula);
    assert_eq!(
        dracula.surface(SurfaceColor::Background),
        Color32::from_rgb(0x28, 0x2A, 0x36)
    );
    assert_eq!(
        dracula.role(SyntaxRole::Keyword),
        Color32::from_rgb(0xFF, 0x79, 0xC6)
    );
}

#[test]
fn built_ins_are_built_once_and_shared() {
    assert!(Arc::ptr_eq(
        &built_in(BuiltInTheme::Dark),
        &built_in(BuiltInTheme::Dark)
    ));
}
