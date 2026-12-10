use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub(crate) type CallbackHandler = Rc<RefCell<Box<dyn FnMut()>>>;

pub enum MenuEntry {
    Button {
        label: String,
        handler: CallbackHandler,
        checked: Option<Rc<Cell<bool>>>,
    },
    Submenu {
        label: String,
        children: Vec<MenuEntry>,
    },
    Separator,
    Exit,
}

impl MenuEntry {
    pub(crate) fn button(
        label: impl Into<String>,
        checked: Option<Rc<Cell<bool>>>,
        on_click: impl FnMut() + 'static,
    ) -> Self {
        Self::Button {
            label: label.into(),
            handler: Rc::new(RefCell::new(Box::new(on_click))),
            checked,
        }
    }

    pub(crate) fn submenu(label: impl Into<String>, children: Vec<MenuEntry>) -> Self {
        Self::Submenu {
            label: label.into(),
            children,
        }
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    pub fn exit() -> Self {
        Self::Exit
    }
}
