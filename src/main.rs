mod colors;
mod explorer;
mod sidebar;
mod state;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;

use crate::explorer::Explorer;

fn main() {
    application().with_assets(assets::AllAssets).run(|cx| {
        init(cx);
        open_window(WindowOptions::default(), cx, |window, cx| {
            def_theme(cx);

            cx.new(|cx| Explorer::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}

/// Define the internal theme we want to use wherever we can
fn def_theme(cx: &mut App) {
    // First update and set the theme to dark mode
    Theme::update(cx, |theme| theme.mode = ThemeMode::Dark);

    // Then apply all theme colors
    Theme::update(cx, |theme| {
        let c = &mut theme.colors;
        let hex = |v: u32| -> Hsla { rgb(v).into() };

        c.background = hex(colors::BG_APP);
        c.foreground = hex(colors::TEXT);
        c.border = hex(colors::BORDER);
        c.muted = hex(colors::BG_RAISED);
        c.muted_foreground = hex(colors::TEXT_MUTED);
        c.accent = hex(colors::BG_HOVER);
        c.accent_foreground = hex(colors::TEXT);
        c.primary = hex(colors::ACCENT);
        c.primary_hover = hex(colors::ACCENT_HOVER);
        c.primary_foreground = hex(colors::ON_ACCENT);
        c.ring = hex(colors::ACCENT);
        c.selection = rgba(colors::ACCENT_SELECTION).into();
        c.popover = hex(colors::BG_RAISED);
        c.popover_foreground = hex(colors::TEXT);

        c.sidebar = hex(colors::BG_SIDEBAR);
        c.sidebar_foreground = hex(colors::TEXT_MUTED);
        c.sidebar_border = hex(colors::BORDER);
        c.sidebar_accent = hex(colors::BG_HOVER);
        c.sidebar_accent_foreground = hex(colors::TEXT);
        c.sidebar_primary = hex(colors::ACCENT);
        c.sidebar_primary_foreground = hex(colors::ON_ACCENT);

        c.table = hex(colors::BG_APP);
        c.table_even = hex(colors::BG_APP);
        c.table_head = hex(colors::BG_APP);
        c.table_head_foreground = hex(colors::TEXT_FAINT);
        c.table_hover = hex(colors::BG_HOVER);
        c.table_active = hex(colors::BG_ACTIVE);
        c.table_active_border = hex(colors::BORDER_STRONG);
        c.table_row_border = hex(colors::BORDER);

        c.list = hex(colors::BG_APP);
        c.list_hover = hex(colors::BG_HOVER);
        c.list_active = hex(colors::BG_ACTIVE);
        c.list_active_border = hex(colors::BORDER_STRONG);
        c.scrollbar = hex(colors::BG_APP);
        c.scrollbar_thumb = hex(colors::BORDER_STRONG);
        c.scrollbar_thumb_hover = hex(colors::TEXT_FAINT);
    });
}
