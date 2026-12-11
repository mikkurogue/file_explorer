use std::path::PathBuf;

use gpui_kit::component::sidebar::{SidebarGroup, SidebarMenu, SidebarMenuItem};
use gpui_kit::*;
use gpui_kit::{
    assets::IconName,
    base::h_flex,
    component::sidebar::{Sidebar, SidebarHeader},
};

use crate::state::AppState;

pub struct SidebarDirectoryView {
    state: Entity<AppState>,
}

impl SidebarDirectoryView {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        Self { state }
    }

    fn nav_item(&self, label: &'static str, icon: IconName, path: PathBuf) -> SidebarMenuItem {
        let app = self.state.clone();
        SidebarMenuItem::new(label)
            .icon(icon)
            .on_click(move |_, _, cx| {
                app.update(cx, |s, cx| s.navigate(path.clone(), cx));
            })
    }
}

impl Render for SidebarDirectoryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let home = std::env::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let state = self.state.read(cx);

        let folders = state.entries.iter().filter(|e| e.is_dir).map(|e| {
            let path = state.cwd.join(&e.name);
            let app = self.state.clone();
            SidebarMenuItem::new(e.name.clone())
                .icon(IconName::Folder)
                .on_click(move |_, _, cx| {
                    app.update(cx, |s, cx| s.navigate(path.clone(), cx));
                })
        });

        Sidebar::new("sidebar")
            .header(
                SidebarHeader::new()
                    .child(h_flex().gap_2().child(IconName::Folder).child("Explorer")),
            )
            .child(
                SidebarGroup::new("Favorites")
                    .child(SidebarMenu::new().child(self.nav_item(
                        "Home",
                        IconName::House,
                        home.clone(),
                    )))
                    .child(SidebarMenu::new().child(self.nav_item(
                        "Downloads",
                        IconName::Download,
                        home.join("Downloads"),
                    )))
                    .child(SidebarMenu::new().child(self.nav_item(
                        "Trash",
                        IconName::Trash,
                        home.join(".local/share/Trash/files"),
                    ))),
            )
            .child(SidebarGroup::new("Folders").child(SidebarMenu::new().children(folders)))
    }
}
