use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub(crate) type Handler = Rc<RefCell<Box<dyn FnMut()>>>;

pub(crate) enum EntryKind {
    Button {
        handler: Handler,
        checked: Option<Rc<Cell<bool>>>,
    },
    Submenu(Vec<MenuEntry>),
}

pub struct MenuEntry {
    pub(crate) label: String,
    pub(crate) kind: EntryKind,
}
