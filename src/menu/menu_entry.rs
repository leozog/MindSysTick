use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub(crate) type CallbackHandler = Rc<RefCell<Box<dyn FnMut()>>>;
pub(crate) type ConditionalHandler = Rc<RefCell<Box<dyn FnMut() -> MenuEntry>>>;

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
    Conditional {
        handler: ConditionalHandler,
    },
    Separator,
    Exit,
}

impl MenuEntry {
    pub fn button(
        label: impl Into<String>,
        checked: Option<bool>,
        on_click: impl FnMut() + 'static,
    ) -> Self {
        let checked = checked.map(|value| Rc::new(Cell::new(value)));
        let checked_on_click = checked.clone();
        let mut on_click = on_click;
        Self::Button {
            label: label.into(),
            handler: Rc::new(RefCell::new(Box::new(move || {
                if let Some(checked) = &checked_on_click {
                    checked.set(!checked.get());
                }
                on_click();
            }))),
            checked,
        }
    }

    pub fn submenu(
        label: impl Into<String>,
        children: impl IntoIterator<Item = MenuEntry>,
    ) -> Self {
        Self::Submenu {
            label: label.into(),
            children: children.into_iter().collect(),
        }
    }

    pub fn conditional(on_rebuild: impl FnMut() -> MenuEntry + 'static) -> Self {
        Self::Conditional {
            handler: Rc::new(RefCell::new(Box::new(on_rebuild))),
        }
    }

    pub fn single_select_list<T, I, L, F>(
        title: impl Into<String>,
        options: I,
        selected: Option<T>,
        on_select: F,
    ) -> Self
    where
        T: Clone + PartialEq + 'static,
        I: IntoIterator<Item = (L, T)>,
        L: Into<String>,
        F: FnMut(T) + 'static,
    {
        let options = options
            .into_iter()
            .map(|(label, value)| (label.into(), value))
            .collect::<Vec<_>>();
        let on_select = Rc::new(RefCell::new(on_select));
        let selected_index = selected
            .as_ref()
            .and_then(|selected| options.iter().position(|(_, value)| value == selected));
        let checked_states = Rc::new(
            (0..options.len())
                .map(|index| Rc::new(Cell::new(Some(index) == selected_index)))
                .collect::<Vec<_>>(),
        );
        let children = options
            .into_iter()
            .enumerate()
            .map(|(index, (label, value))| {
                let on_select = Rc::clone(&on_select);
                let checked_states = checked_states.clone();
                let checked = Rc::clone(&checked_states[index]);
                Self::Button {
                    label,
                    handler: Rc::new(RefCell::new(Box::new(move || {
                        for (checked_index, state) in checked_states.iter().enumerate() {
                            state.set(checked_index == index);
                        }
                        (on_select.borrow_mut())(value.clone());
                    }))),
                    checked: Some(checked),
                }
            })
            .collect::<Vec<_>>();

        Self::Submenu {
            label: title.into(),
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
