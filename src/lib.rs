//! Zixiao Laboratories UI Kits for GPUI.
mod button;
mod collection;
mod color;
mod display;
mod field;
mod pattern;
#[cfg(test)]
mod tests;
mod theme;

pub use button::{Button, Size, Variant};
pub use collection::{ListBox, Sort, Table};
pub use color::{ColorArea, hex};
pub use display::{column, icon, row};
pub use field::{Autocomplete, DateField, TextField, range_calendar, search_field};
/// Native controls, input state, focus management and overlays.
pub use gpui_component as native;
pub use gpui_kit_assets::{AllAssets as Assets, IconName};
pub use native::{
    Placement, Root, WindowExt,
    accordion::Accordion,
    alert::Alert,
    avatar::{Avatar, AvatarGroup},
    breadcrumb::{Breadcrumb as Breadcrumbs, BreadcrumbItem},
    calendar::{Calendar, CalendarState, Date},
    checkbox::Checkbox,
    color_picker::{ColorPicker, ColorPickerState},
    combobox::{Combobox as ComboBox, ComboboxState as ComboBoxState},
    date_picker::{DatePicker, DatePickerState},
    dialog::{AlertDialog, Dialog as Modal},
    form::{Field, Form},
    input::{
        Input, InputEvent, InputGroup, InputGroupAddon, InputState, NumberInput as NumberField,
        OtpInput as InputOTP, OtpState, Textarea as TextArea, TextareaState as TextAreaState,
    },
    label::Label,
    link::Link,
    menu::{DropdownMenu, PopupMenuItem},
    notification::Notification as Toast,
    pagination::Pagination,
    popover::Popover,
    progress::{Progress as ProgressBar, ProgressCircle},
    radio::{Radio, RadioGroup},
    select::{Select, SelectState},
    sheet::Sheet,
    skeleton::Skeleton,
    slider::{Slider, SliderState},
    spinner::Spinner,
    tab::{Tab, TabBar as Tabs},
    time_field::{TimeField, TimeFieldState},
    toolbar::Toolbar,
    tooltip::Tooltip,
};
pub use pattern::Pattern;
pub use theme::{Mode, Style, Theme};

/// Call once, before opening windows. Mount `native::Root` on each window.
pub fn init(theme: Theme, cx: &mut gpui::App) {
    native::init(cx);
    theme.apply(cx);
}
