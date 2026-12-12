use std::path::PathBuf;

use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gpui_kit::{
    assets::IconName,
    base::{h_flex, v_flex},
};
use gpui_kit::{
    base::input::InputState,
    component::breadcrumb::{Breadcrumb, BreadcrumbItem},
};

use crate::sidebar::SidebarDirectoryView;
use crate::state::AppState;

pub struct Explorer {
    state: Entity<AppState>,
    sidebar: Entity<SidebarDirectoryView>,
    search: Entity<InputState>,
}

impl Explorer {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = cx.new(|_| AppState::new());

        cx.observe(&state, |_, _, cx| cx.notify()).detach();

        let sidebar = cx.new(|cx| SidebarDirectoryView::new(state.clone(), cx));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Find a file..."));

        Self {
            state,
            sidebar,
            search,
        }
    }

    fn render_search_bar(&self) -> impl IntoElement {
        div()
            .w_64()
            .child(Input::new(&self.search).prefix(IconName::Search).small())
    }

    fn render_top_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.state.clone();
        let cwd = self.state.read(cx).cwd.clone();

        let crumbs = cwd
            .ancestors()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|p| {
                let label = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "/".to_string());
                let target = p.to_path_buf();
                let app = app.clone();
                BreadcrumbItem::new(label).on_click(move |_, _, cx| {
                    app.update(cx, |s, cx| s.navigate(target.clone(), cx));
                })
            });

        h_flex()
            .h_10()
            .px_3()
            .justify_between()
            .items_center()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(Breadcrumb::new().children(crumbs))
            .child(self.render_search_bar())
    }

    fn render_file_table(&self, cx: &App) -> impl IntoElement {
        let state = self.state.read(cx);
        let hover_bg = cx.theme().table_hover;
        let selected_bg = cx.theme().table_active;
        let query = self.search.read(cx).value().to_lowercase();

        Table::new()
            .child(
                TableHeader::new().child(
                    TableRow::new()
                        .child(TableHead::new().child("Name"))
                        .child(TableHead::new().child("Type"))
                        .child(TableHead::new().text_right().child("Size")),
                ),
            )
            .child(
                TableBody::new().children(
                    state
                        .entries
                        .iter()
                        .filter(|p| -> bool {
                            if self.search.read(cx).value().is_empty() {
                                true
                            } else {
                                p.name.to_lowercase().contains(&query)
                            }
                        })
                        .enumerate()
                        .map(|(ix, e)| {
                            let icon = if e.is_dir {
                                IconName::Folder
                            } else {
                                IconName::File
                            };
                            let path = state.cwd.join(&e.name);
                            let is_selected = state.selected.as_deref() == Some(path.as_path());
                            let target = OpenTarget {
                                app: self.state.clone(),
                                path,
                                is_dir: e.is_dir,
                            };

                            TableRow::new()
                                .hover(|style| style.bg(hover_bg))
                                .when(is_selected, |row| row.bg(selected_bg))
                                .child(
                                    TableCell::new().child(
                                        row_cell(("name", ix), target.clone())
                                            .gap_2()
                                            .child(icon)
                                            .child(e.name.clone()),
                                    ),
                                )
                                .child(TableCell::new().child(
                                    row_cell(("type", ix), target.clone()).child(if e.is_dir {
                                        "Folder"
                                    } else {
                                        "File"
                                    }),
                                ))
                                .child(TableCell::new().text_right().child(
                                    row_cell(("size", ix), target).justify_end().child(
                                        if e.is_dir {
                                            String::new()
                                        } else {
                                            if e.size < 1024 {
                                                format!("{} B", e.size)
                                            } else if e.size > 1024 && e.size < 1024 * 1024 {
                                                format!("{} Kib", e.size / 1024)
                                            } else if e.size > 1024 && e.size < 1024 * 1024 * 1024 {
                                                format!("{} Mib", e.size / 1024 / 1024)
                                            } else if e.size > 1024
                                                && e.size < 1024 * 1024 * 1024 * 1024
                                            {
                                                format!("{} Gib", e.size / 1024 / 1024 / 1024)
                                            } else {
                                                format!("-")
                                            }
                                        },
                                    ),
                                ))
                        }),
                ),
            )
    }
}

#[derive(Clone)]
struct OpenTarget {
    app: Entity<AppState>,
    path: PathBuf,
    is_dir: bool,
}

impl OpenTarget {
    fn select(&self, cx: &mut App) {
        self.app.update(cx, |s, cx| s.select(self.path.clone(), cx));
    }

    fn open(&self, cx: &mut App) {
        if self.is_dir {
            self.app
                .update(cx, |s, cx| s.navigate(self.path.clone(), cx));
        } else if let Err(err) = open::that_detached(&self.path) {
            eprintln!("could not open {}: {err}", self.path.display());
        }
    }
}

fn row_cell(id: impl Into<ElementId>, target: OpenTarget) -> Stateful<Div> {
    h_flex()
        .id(id)
        .size_full()
        .items_center()
        .cursor_pointer()
        .on_click(move |event, _, cx| match event.click_count() {
            1 => target.select(cx),
            2 => target.open(cx),
            _ => {}
        })
}

impl Render for Explorer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex().size_full().child(self.sidebar.clone()).child(
            v_flex()
                .flex_1()
                .h_full()
                .bg(cx.theme().background)
                .text_color(cx.theme().foreground)
                .min_w_0()
                .child(self.render_top_bar(cx))
                .child(
                    div()
                        .id("file-table")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .child(self.render_file_table(cx)),
                ),
        )
    }
}
