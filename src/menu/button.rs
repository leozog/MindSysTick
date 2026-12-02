use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::{EntryKind, MenuEntry};

pub struct Button<F> {
    label: String,
    on_click: F,
    checked: Option<bool>,
}

impl<F> Button<F> {
    pub fn new(label: impl Into<String>, on_click: F) -> Self {
        Self {
            label: label.into(),
            on_click,
            checked: None,
        }
    }

    #[allow(dead_code)]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
}

impl<F> From<Button<F>> for MenuEntry
where
    F: FnMut() + 'static,
{
    fn from(button: Button<F>) -> Self {
        let checked = button.checked.map(|value| Rc::new(Cell::new(value)));
        let checked_on_click = checked.clone();
        let mut on_click = button.on_click;
        let handler = Rc::new(RefCell::new(Box::new(move || {
            if let Some(checked) = &checked_on_click {
                checked.set(!checked.get());
            }
            on_click();
        }) as Box<dyn FnMut()>));

        Self {
            label: button.label,
            kind: EntryKind::Button { handler, checked },
        }
    }
}
