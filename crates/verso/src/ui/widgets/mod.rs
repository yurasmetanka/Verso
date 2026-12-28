//! The widgets. Each is a plain struct: place it, draw it, feed it gestures.
//!
//! The redesign's shared parts are `status_bar`, `bottom_bar`, `side_panel`,
//! `action_panel`, `tile`, `level_column`, `page_header`, `progress`,
//! `search_field` and `keyboard`: pages move to them one by one. They take their
//! looks from `Theme::text` and `Theme::sizes`.

pub mod action_panel;
pub mod bottom_bar;
pub mod busy;
pub mod button;
pub mod grid;
pub mod keyboard;
pub mod level_column;
pub mod light_popup;
pub mod list;
pub mod page_header;
pub mod pager;
pub mod popup_menu;
pub mod progress;
pub mod qr;
pub mod rotation_picker;
pub mod search_field;
pub mod segmented;
pub mod sheet;
pub mod side_panel;
pub mod slider;
pub mod status_bar;
pub mod stepper;
pub mod text_area;
pub mod text_field;
pub mod tile;
pub mod toast;
pub mod toggle;
pub mod top_bar;

pub use action_panel::{ActionPanel, PanelRow};
pub use bottom_bar::{BottomBar, NavButton};
pub use busy::BusyDots;
pub use button::{Button, ButtonKind, IconButton};
pub use grid::{Grid, GridEvent, Headings};
pub use light_popup::{LightPart, LightPopup};
pub use list::{List, ListEvent, Row};
pub use page_header::PageHeader;
pub use pager::{Pager, PagerEvent};
pub use popup_menu::{MenuEvent, PopupMenu};
pub use progress::{BarLook, Mark, draw_chapter_bar, draw_progress};
pub use qr::draw_qr;
pub use rotation_picker::RotationPicker;
pub use search_field::{SearchField, SearchFieldEvent};
pub use segmented::{Segment, Segmented};
pub use sheet::Sheet;
pub use slider::{Slider, SliderEvent};
pub use status_bar::StatusBar;
pub use stepper::{SideLabel, Step, Stepper};
pub use tile::{Tile, first_fitting};
pub use toast::Toast;
pub use toggle::{Toggle, ToggleCell};
pub use top_bar::TopBar;

pub use keyboard::{Keyboard, KeyboardLayout, KeyboardState, fix_keyboard_layouts, with_layout};
pub use text_area::TextArea;
pub use text_field::TextField;
