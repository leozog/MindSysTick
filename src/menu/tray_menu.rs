use super::{EntryKind, Handler, MenuEntry};
use ldtray::{Event, Icon, Menu, MenuItem, Tray, TrayConfig};

pub struct TrayMenu {
    tray: Tray,
    entries: Vec<MenuEntry>,
    handlers: Vec<Handler>,
}

impl TrayMenu {
    pub fn new(
        title: impl Into<String>,
        entries: impl IntoIterator<Item = MenuEntry>,
    ) -> ldtray::Result<Self> {
        let entries = entries.into_iter().collect::<Vec<_>>();
        let (menu, handlers) = build_menu(&entries)?;
        let icon = Icon::from_rgba(1, 1, vec![40, 120, 220, 255])?;
        let tray = Tray::new(TrayConfig::new(icon).tooltip(title).menu(menu))?;

        Ok(Self {
            tray,
            entries,
            handlers,
        })
    }

    pub fn run(self) -> ldtray::Result<()> {
        let Self {
            tray,
            entries,
            handlers,
        } = self;
        let handle = tray.handle();

        tray.run(move |event| {
            if let Event::Menu(id) = event
                && let Ok(index) = usize::try_from(id.0)
                && let Some(handler) = handlers.get(index)
            {
                handler.borrow_mut()();
                match build_menu(&entries) {
                    Ok((menu, _)) => {
                        if let Err(error) = handle.set_menu(menu) {
                            eprintln!("Failed to update tray menu: {error}");
                        }
                    }
                    Err(error) => eprintln!("Failed to rebuild tray menu: {error}"),
                }
            }
        })
    }
}

fn build_menu(entries: &[MenuEntry]) -> ldtray::Result<(Menu, Vec<Handler>)> {
    fn build_item(entry: &MenuEntry, handlers: &mut Vec<Handler>) -> ldtray::Result<MenuItem> {
        match &entry.kind {
            EntryKind::Button { handler, checked } => {
                let id = u32::try_from(handlers.len())
                    .map_err(|_| ldtray::Error::Backend("too many tray menu buttons".to_owned()))?;
                handlers.push(handler.clone());
                Ok(match checked {
                    Some(checked) => MenuItem::checkbox(id, &entry.label, checked.get()),
                    None => MenuItem::button(id, &entry.label),
                })
            }
            EntryKind::Submenu(children) => {
                let children = children
                    .iter()
                    .map(|child| build_item(child, handlers))
                    .collect::<ldtray::Result<Vec<_>>>()?;
                Ok(MenuItem::submenu(&entry.label, children))
            }
        }
    }

    let mut menu = Menu::new();
    let mut handlers = Vec::new();
    for entry in entries {
        menu = menu.item(build_item(entry, &mut handlers)?);
    }

    Ok((menu, handlers))
}

#[cfg(test)]
mod tests {
    use super::build_menu;
    use crate::menu::{Button, SingleSelectList};
    use ldtray::MenuItem;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn list_values_and_buttons_dispatch_to_their_callbacks() {
        let selected = Rc::new(Cell::new(0));
        let selected_by_list = Rc::clone(&selected);
        let clicked = Rc::new(Cell::new(false));
        let clicked_by_button = Rc::clone(&clicked);

        let entries = vec![
            SingleSelectList::new("Volume", [("Low", 1), ("High", 2)], move |value| {
                selected_by_list.set(value)
            })
            .selected(1)
            .into(),
            Button::new("Test", move || clicked_by_button.set(true))
                .checked(false)
                .into(),
        ];

        let (menu, handlers) = build_menu(&entries).unwrap();
        assert_eq!(menu.items().len(), 2);
        match &menu.items()[0] {
            MenuItem::Submenu { items, .. } => {
                assert_eq!(items.len(), 2);
                assert!(matches!(
                    &items[0],
                    MenuItem::Button { id, .. } if id.0 == 0
                ));
                assert!(matches!(
                    &items[0],
                    MenuItem::Button {
                        checked: Some(true),
                        ..
                    }
                ));
                assert!(matches!(
                    &items[1],
                    MenuItem::Button {
                        checked: Some(false),
                        ..
                    }
                ));
            }
            item => panic!("expected submenu, got {item:?}"),
        }

        handlers[1].borrow_mut()();
        let (updated_menu, _) = build_menu(&entries).unwrap();
        match &updated_menu.items()[0] {
            MenuItem::Submenu { items, .. } => {
                assert!(matches!(
                    &items[0],
                    MenuItem::Button {
                        checked: Some(false),
                        ..
                    }
                ));
                assert!(matches!(
                    &items[1],
                    MenuItem::Button {
                        checked: Some(true),
                        ..
                    }
                ));
            }
            item => panic!("expected submenu, got {item:?}"),
        }

        handlers[2].borrow_mut()();
        let (updated_menu, _) = build_menu(&entries).unwrap();
        assert!(matches!(
            &updated_menu.items()[1],
            MenuItem::Button {
                checked: Some(true),
                ..
            }
        ));

        assert_eq!(selected.get(), 2);
        assert!(clicked.get());
    }

    #[test]
    fn empty_menu_builds_without_handlers() {
        let (menu, handlers) = build_menu(&[]).unwrap();

        assert!(menu.is_empty());
        assert!(handlers.is_empty());
    }
}
