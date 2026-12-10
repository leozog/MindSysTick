use std::cell::RefCell;
use std::rc::Rc;

use super::MenuEntry;

pub struct SingleSelectList<T, F> {
    title: String,
    options: Vec<(String, T)>,
    on_select: F,
    selected: Option<T>,
    checkmarks: bool,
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
            checkmarks: true,
        }
    }

    pub fn selected(mut self, value: T) -> Self {
        self.selected = Some(value);
        self
    }

    pub fn without_checkmarks(mut self) -> Self {
        self.checkmarks = false;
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
        let checked_states = list.checkmarks.then(|| {
            Rc::new(
                (0..list.options.len())
                    .map(|index| Rc::new(std::cell::Cell::new(Some(index) == selected_index)))
                    .collect::<Vec<_>>(),
            )
        });
        let options = list
            .options
            .into_iter()
            .enumerate()
            .map(|(index, (label, value))| {
                let on_select = Rc::clone(&on_select);
                let checked_states = checked_states.clone();
                let checked = checked_states
                    .as_ref()
                    .map(|states| Rc::clone(&states[index]));
                MenuEntry::button(label, checked, move || {
                    if let Some(checked_states) = &checked_states {
                        for (checked_index, state) in checked_states.iter().enumerate() {
                            state.set(checked_index == index);
                        }
                    }
                    (on_select.borrow_mut())(value.clone());
                })
            })
            .collect();

        MenuEntry::submenu(list.title, options)
    }
}
