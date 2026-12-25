use crate::{IconName, Theme, column, icon, row};
use gpui::{prelude::*, *};

type Selection = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// Small, controlled single-selection list. Indices always refer to the supplied order.
#[derive(IntoElement)]
pub struct ListBox {
    id: ElementId,
    items: Vec<SharedString>,
    selected: Option<usize>,
    select: Selection,
}

impl ListBox {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: Option<usize>,
        select: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected,
            select: Box::new(select),
        }
    }
}

impl RenderOnce for ListBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let select = std::rc::Rc::new(self.select);
        let len = self.items.len();
        let cursor = self.selected.unwrap_or(0).min(len.saturating_sub(1));
        t.card()
            .id(self.id)
            .role(Role::ListBox)
            .focusable()
            .tab_index(0)
            .p(px(5.))
            .focus_visible(|s| s.border_color(t.focus))
            .when(len == 0, |el| {
                el.child(div().p_3().text_color(t.muted).child("没有匹配项"))
            })
            .children(self.items.into_iter().enumerate().map(|(i, label)| {
                let selected = Some(i) == self.selected;
                let click = select.clone();
                row()
                    .id(("option", i))
                    .role(Role::ListBoxOption)
                    .aria_selected(selected)
                    .aria_label(label.clone())
                    .h(px(36.))
                    .px(px(12.))
                    .justify_between()
                    .cursor_pointer()
                    .rounded(px(t.radius_sm))
                    .hover(|s| s.bg(t.subtle))
                    .child(label)
                    .when(selected, |el| {
                        el.bg(t.ink.opacity(0.1))
                            .text_color(t.ink)
                            .child(icon(IconName::Check, 15.))
                    })
                    .on_click(move |_, window, cx| click(i, window, cx))
            }))
            .on_key_down(move |ev, window, cx| {
                if len == 0 {
                    return;
                }
                let next = match ev.keystroke.key.as_str() {
                    "up" => cursor.saturating_sub(1),
                    "down" => (cursor + 1).min(len - 1),
                    "home" => 0,
                    "end" => len - 1,
                    "enter" | "space" => cursor,
                    _ => return,
                };
                select(next, window, cx);
                cx.stop_propagation();
            })
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

impl Sort {
    pub fn toggle(self, column: usize) -> Self {
        Self {
            column,
            descending: column == self.column && !self.descending,
        }
    }
}

/// A compact, typed table for small datasets. For virtualized tables see `native::table`.
#[derive(IntoElement)]
pub struct Table<const N: usize> {
    id: ElementId,
    columns: [SharedString; N],
    rows: Vec<[SharedString; N]>,
    sort: Option<(Sort, Selection)>,
}

impl<const N: usize> Table<N> {
    pub fn new(id: impl Into<ElementId>, columns: [impl Into<SharedString>; N]) -> Self {
        Self {
            id: id.into(),
            columns: columns.map(Into::into),
            rows: Vec::new(),
            sort: None,
        }
    }

    pub fn row(mut self, cells: [impl Into<SharedString>; N]) -> Self {
        self.rows.push(cells.map(Into::into));
        self
    }

    pub fn sortable(
        mut self,
        sort: Sort,
        on_column: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.sort = Some((sort, Box::new(on_column)));
        self
    }
}

impl<const N: usize> RenderOnce for Table<N> {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let sort = self
            .sort
            .map(|(sort, callback)| (sort, std::rc::Rc::new(callback)));
        if let Some((sort, _)) = &sort
            && sort.column < N
        {
            self.rows.sort_by(|a, b| {
                let order = a[sort.column].cmp(&b[sort.column]);
                if sort.descending {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        let header = row().id("header").role(Role::Row).bg(t.subtle).children(
            self.columns.into_iter().enumerate().map(|(i, name)| {
                row()
                    .id(("col", i))
                    .role(Role::ColumnHeader)
                    .aria_label(name.clone())
                    .flex_1()
                    .px(px(12.))
                    .h(px(38.))
                    .gap(px(7.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name)
                    .when_some(sort.clone(), |el, (state, select)| {
                        el.focusable()
                            .tab_index(0)
                            .cursor_pointer()
                            .focus_visible(|s| s.text_color(t.ink))
                            .when(state.column == i, |el| {
                                el.child(icon(
                                    if state.descending {
                                        IconName::ArrowDown
                                    } else {
                                        IconName::ArrowUp
                                    },
                                    13.,
                                ))
                            })
                            .on_click(move |_, window, cx| select(i, window, cx))
                    })
            }),
        );
        column()
            .id(self.id)
            .role(Role::Table)
            .rounded(px(t.radius))
            .overflow_hidden()
            .border_1()
            .border_color(t.border)
            .child(header)
            .children(self.rows.into_iter().enumerate().map(|(i, cells)| {
                row()
                    .id(("row", i))
                    .role(Role::Row)
                    .border_t_1()
                    .border_color(t.border)
                    .h(px(40.))
                    .children(cells.into_iter().enumerate().map(|(j, cell)| {
                        div()
                            .id(("cell", j))
                            .role(Role::Cell)
                            .flex_1()
                            .px(px(12.))
                            .truncate()
                            .child(cell)
                    }))
            }))
    }
}
