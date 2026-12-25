use gpui::{ElementId, Entity};
use gpui_component::{
    Selectable, Sizable, Size,
    checkbox::Checkbox,
    select::{Select, SelectState},
    switch::Switch,
    tab::{Tab, TabBar},
};

pub(crate) type SelectItems = Vec<&'static str>;

/// Creates the app's standard multi-select control.
pub(crate) fn checkbox(id: impl Into<ElementId>, label: &'static str, checked: bool) -> Checkbox {
    Checkbox::new(id)
        .label(label)
        .checked(checked)
        .with_size(Size::Medium)
}

/// Creates the app's standard single-value boolean control.
pub(crate) fn switch(id: impl Into<ElementId>, checked: bool) -> Switch {
    Switch::new(id).checked(checked).with_size(Size::Medium)
}

/// Creates the app's standard dropdown. The component supplies a trailing
/// chevron and uses the shared theme for hover, focus, and selected states.
pub(crate) fn dropdown(state: &Entity<SelectState<SelectItems>>) -> Select<SelectItems> {
    Select::new(state).with_size(Size::Medium)
}

/// Creates the shared tool tab bar style.
pub(crate) fn tab_bar() -> TabBar {
    TabBar::new("tool-tabs").underline().with_size(Size::Large)
}

/// Creates a standard tool tab. Callers attach route and close handlers.
pub(crate) fn tab(label: impl Into<gpui::SharedString>, selected: bool) -> Tab {
    Tab::new().label(label).selected(selected)
}
