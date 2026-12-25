use crate::{CalendarState, Date, Input, InputState, Theme, column};
use gpui::{prelude::*, *};
use gpui_component::{
    IndexPath,
    list::{ListDelegate, ListItem, ListState},
};

pub fn search_field(state: &Entity<InputState>, label: impl Into<SharedString>) -> Input {
    Input::new(state)
        .prefix(crate::icon(crate::IconName::Search, 16.))
        .cleanable(true)
        .aria_label(label)
}

/// A date editor with an ISO calendar mask and Gregorian validation.
pub struct DateField {
    pub state: Entity<InputState>,
}

impl DateField {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .mask_pattern("9999-99-99")
                .placeholder("YYYY-MM-DD")
        });
        Self { state }
    }

    pub fn value(&self, cx: &App) -> Option<jiff::civil::Date> {
        self.state.read(cx).value().parse().ok()
    }

    pub fn input(&self, label: impl Into<SharedString>, cx: &App) -> TextField {
        let field = TextField::new(label, &self.state);
        if self.state.read(cx).value().len() == 10 && self.value(cx).is_none() {
            field.error("请输入有效的日期。")
        } else {
            field
        }
    }
}

/// Local suggestions for a native input. The popup keeps keyboard focus in the
/// editor, supports arrow keys, and commits the choice through the undo stack.
pub struct Autocomplete {
    pub state: Entity<InputState>,
    list: Entity<ListState<Suggestions>>,
}

impl Autocomplete {
    pub fn new(
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let state = cx.new(|cx| InputState::new(window, cx));
        let options: Vec<_> = options.into_iter().map(Into::into).collect();
        let list = cx.new(|cx| {
            ListState::new(
                Suggestions {
                    state: state.clone(),
                    results: options.clone(),
                    options,
                    selected: None,
                },
                window,
                cx,
            )
        });
        Self { state, list }
    }

    pub fn input(&self, label: impl Into<SharedString>) -> Input {
        search_field(&self.state, label).list(&self.list)
    }
}

struct Suggestions {
    state: Entity<InputState>,
    options: Vec<SharedString>,
    results: Vec<SharedString>,
    selected: Option<IndexPath>,
}

impl ListDelegate for Suggestions {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let query = query.trim().to_lowercase();
        self.selected = None;
        self.results = self
            .options
            .iter()
            .filter(|option| {
                let name = option.to_lowercase();
                name != query && name.contains(&query)
            })
            .cloned()
            .collect();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.results.len()
    }

    fn render_item(
        &mut self,
        index: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let label = self.results.get(index.row)?.clone();
        Some(
            ListItem::new(index.row)
                .accessibility_label(label.clone())
                .child(label),
        )
    }

    fn set_selected_index(
        &mut self,
        index: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected = index;
    }

    fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        if let Some(label) = self.selected.and_then(|index| self.results.get(index.row)) {
            self.state
                .update(cx, |input, cx| input.replace_all(label.clone(), window, cx));
        }
    }
}

/// Calendar selection policy lives in the state, not the rendering component.
pub fn range_calendar(window: &mut Window, cx: &mut Context<CalendarState>) -> CalendarState {
    let mut state = CalendarState::new(window, cx);
    state.apply_date(Date::Range(None, None));
    state
}

/// A labelled native editor. Keep `InputState` in the view so IME composition,
/// selection and undo survive renders and changes of appearance.
#[derive(IntoElement)]
pub struct TextField {
    input: Input,
    label: SharedString,
    description: Option<SharedString>,
    error: Option<SharedString>,
}

impl TextField {
    pub fn new(label: impl Into<SharedString>, state: &Entity<InputState>) -> Self {
        let label = label.into();
        Self {
            input: Input::new(state).aria_label(label.clone()),
            label,
            description: None,
            error: None,
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.input = self.input.disabled(disabled);
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let invalid = self.error.is_some();
        column()
            .gap(px(7.))
            .w_full()
            .child(div().font_weight(FontWeight::MEDIUM).child(self.label))
            .child(self.input.when(invalid, |el| el.border_color(theme.error)))
            .when_some(self.error.or(self.description), |el, message| {
                el.child(
                    div()
                        .text_size(px(13.))
                        .text_color(if invalid { theme.error } else { theme.muted })
                        .child(message),
                )
            })
    }
}
