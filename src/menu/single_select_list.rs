use std::cell::RefCell;
use std::rc::Rc;

use super::{EntryKind, MenuEntry};

pub struct SingleSelectList<T, F> {
    title: String,
    options: Vec<(String, T)>,
    on_select: F,
    selected: Option<T>,
}

impl<T, F> SingleSelectList<T, F> {
    pub fn new<I, L>(title: impl Into<String>, options: I, on_select: F) -> Self
    where
        I: IntoIterator<Item = (L, T)>,
        L: Into<String>,
    {
        Self {
            title: title.into(),
            options: options
                .into_iter()
                .map(|(label, value)| (label.into(), value))
                .collect(),
            on_select,
            selected: None,
        }
    }

    pub fn selected(mut self, value: T) -> Self {
        self.selected = Some(value);
        self
    }
}

impl<T, F> From<SingleSelectList<T, F>> for MenuEntry
where
    T: Clone + PartialEq + 'static,
    F: FnMut(T) + 'static,
{
    fn from(list: SingleSelectList<T, F>) -> Self {
        let on_select = Rc::new(RefCell::new(list.on_select));
        let selected_index = list
            .selected
            .as_ref()
            .and_then(|selected| list.options.iter().position(|(_, value)| value == selected));
        let checked_states = Rc::new(
            (0..list.options.len())
                .map(|index| Rc::new(std::cell::Cell::new(Some(index) == selected_index)))
                .collect::<Vec<_>>(),
        );
        let options = list
            .options
            .into_iter()
            .enumerate()
            .map(|(index, (label, value))| {
                let on_select = Rc::clone(&on_select);
                let checked_states = Rc::clone(&checked_states);
                let checked = Rc::clone(&checked_states[index]);
                MenuEntry {
                    label,
                    kind: EntryKind::Button {
                        handler: Rc::new(RefCell::new(Box::new(move || {
                            for (checked_index, state) in checked_states.iter().enumerate() {
                                state.set(checked_index == index);
                            }
                            (on_select.borrow_mut())(value.clone());
                        })
                            as Box<dyn FnMut()>)),
                        checked: Some(checked),
                    },
                }
            })
            .collect();

        Self {
            label: list.title,
            kind: EntryKind::Submenu(options),
        }
    }
}
