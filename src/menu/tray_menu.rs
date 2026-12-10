use super::{CallbackHandler, MenuEntry};
use ldtray::{Event, Icon, Menu, MenuItem, Tray, TrayConfig};

enum MenuAction {
    Callback(CallbackHandler),
    Exit,
}

struct BuiltMenu {
    menu: Menu,
    handlers: Vec<MenuAction>,
}

pub struct TrayMenu {
    tray: Tray,
    entries: Vec<MenuEntry>,
    handlers: Vec<MenuAction>,
}

impl TrayMenu {
    pub fn new(
        title: impl Into<String>,
        icon: [u8; 16 * 16 * 4],
        entries: impl IntoIterator<Item = MenuEntry>,
    ) -> ldtray::Result<Self> {
        let entries = entries.into_iter().collect::<Vec<_>>();
        let BuiltMenu { menu, handlers } = build_menu(&entries)?;
        let icon = Icon::from_rgba(16, 16, icon.to_vec())?;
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
            mut handlers,
        } = self;
        let handle = tray.handle();

        tray.run(move |event| {
            if let Event::Menu(id) = event {
                match get_handler(id.0, &handlers) {
                    Some(MenuAction::Callback(handler)) => {
                        handler.borrow_mut()();
                        match build_menu(&entries) {
                            Ok(BuiltMenu {
                                menu,
                                handlers: updated_handlers,
                            }) => match handle.set_menu(menu) {
                                Ok(()) => handlers = updated_handlers,
                                Err(error) => {
                                    eprintln!("Failed to update tray menu: {error}")
                                }
                            },
                            Err(error) => eprintln!("Failed to rebuild tray menu: {error}"),
                        }
                    }
                    Some(MenuAction::Exit) => {
                        if let Err(error) = handle.quit() {
                            eprintln!("Failed to exit tray application: {error}");
                        }
                    }
                    None => {}
                }
            }
        })
    }
}

fn build_menu(entries: &[MenuEntry]) -> ldtray::Result<BuiltMenu> {
    fn build_item(entry: &MenuEntry, handlers: &mut Vec<MenuAction>) -> ldtray::Result<MenuItem> {
        match entry {
            MenuEntry::Button {
                label,
                handler,
                checked,
            } => {
                let id = get_new_id(handlers)?;
                handlers.push(MenuAction::Callback(handler.clone()));
                Ok(match checked {
                    Some(checked) => MenuItem::checkbox(id, label, checked.get()),
                    None => MenuItem::button(id, label),
                })
            }
            MenuEntry::Submenu { label, children } => {
                let children = children
                    .iter()
                    .map(|child| build_item(child, handlers))
                    .collect::<ldtray::Result<Vec<_>>>()?;
                Ok(MenuItem::submenu(label, children))
            }
            MenuEntry::Separator => Ok(MenuItem::separator()),
            MenuEntry::Exit => {
                let id = get_new_id(handlers)?;
                handlers.push(MenuAction::Exit);
                Ok(MenuItem::button(id, "Exit"))
            }
        }
    }

    let mut menu = Menu::new();
    let mut handlers = Vec::new();
    for entry in entries {
        menu = menu.item(build_item(entry, &mut handlers)?);
    }

    Ok(BuiltMenu { menu, handlers })
}

fn get_new_id(handlers: &[MenuAction]) -> ldtray::Result<u32> {
    handlers
        .len()
        .checked_add(1)
        .and_then(|id| u32::try_from(id).ok())
        .ok_or_else(|| ldtray::Error::Backend("too many tray menu buttons".to_owned()))
}

fn get_handler(menu_id: u32, handlers: &[MenuAction]) -> Option<&MenuAction> {
    let index = usize::try_from(menu_id.checked_sub(1)?).ok()?;
    handlers.get(index)
}

#[cfg(test)]
mod tests {
    use super::{MenuAction, build_menu, get_handler};
    use crate::menu::{Button, MenuEntry, SingleSelectList};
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

        let built = build_menu(&entries).unwrap();
        let menu = &built.menu;
        let handlers = &built.handlers;
        assert_eq!(menu.items().len(), 2);
        match &menu.items()[0] {
            MenuItem::Submenu { items, .. } => {
                assert_eq!(items.len(), 2);
                assert!(matches!(
                    &items[0],
                    MenuItem::Button { id, .. } if id.0 == 1
                ));
                assert!(matches!(
                    &items[1],
                    MenuItem::Button { id, .. } if id.0 == 2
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

        invoke_callback(&handlers[1]);
        let updated_menu = build_menu(&entries).unwrap();
        match &updated_menu.menu.items()[0] {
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

        invoke_callback(&handlers[2]);
        let updated_menu = build_menu(&entries).unwrap();
        assert!(matches!(
            &updated_menu.menu.items()[1],
            MenuItem::Button {
                id,
                checked: Some(true),
                ..
            } if id.0 == 3
        ));

        assert_eq!(selected.get(), 2);
        assert!(clicked.get());
    }

    #[test]
    fn separator_and_exit_entries_keep_order_and_only_exit_uses_an_id() {
        let entries = vec![
            Button::new("Test", || {}).into(),
            MenuEntry::separator(),
            MenuEntry::exit(),
        ];
        let built = build_menu(&entries).unwrap();
        let menu = &built.menu;
        let handlers = &built.handlers;

        assert_eq!(menu.items().len(), 3);
        assert!(matches!(menu.items()[1], MenuItem::Separator));
        assert!(matches!(
            menu.items()[2],
            MenuItem::Button { id, ref label, .. } if id.0 == 2 && label == "Exit"
        ));
        assert_eq!(handlers.len(), 2);
        assert!(matches!(&handlers[1], MenuAction::Exit));
        assert!(matches!(get_handler(2, &handlers), Some(MenuAction::Exit)));
    }

    #[test]
    fn handler_lookup_uses_one_based_menu_ids() {
        let built = build_menu(&[Button::new("One", || {}).into()]).unwrap();
        let handlers = &built.handlers;

        assert!(get_handler(0, &handlers).is_none());
        let looked_up = match get_handler(1, &handlers).unwrap() {
            MenuAction::Callback(handler) => handler,
            MenuAction::Exit => panic!("expected button callback"),
        };
        let stored = match &handlers[0] {
            MenuAction::Callback(handler) => handler,
            MenuAction::Exit => panic!("expected button callback"),
        };
        assert!(Rc::ptr_eq(looked_up, stored));
        assert!(get_handler(2, &handlers).is_none());
    }

    #[test]
    fn list_without_checkmarks_keeps_options_unchecked() {
        let entries = vec![
            SingleSelectList::new("Suspend Sound", [("15 min", 15), ("30 min", 30)], |_| {})
                .without_checkmarks()
                .into(),
        ];
        let built = build_menu(&entries).unwrap();
        let menu = &built.menu;
        let handlers = &built.handlers;

        match &menu.items()[0] {
            MenuItem::Submenu { items, .. } => {
                assert!(
                    items
                        .iter()
                        .all(|item| matches!(item, MenuItem::Button { checked: None, .. }))
                );
            }
            item => panic!("expected submenu, got {item:?}"),
        }

        invoke_callback(&handlers[0]);
        let updated_menu = build_menu(&entries).unwrap();
        match &updated_menu.menu.items()[0] {
            MenuItem::Submenu { items, .. } => {
                assert!(
                    items
                        .iter()
                        .all(|item| matches!(item, MenuItem::Button { checked: None, .. }))
                );
            }
            item => panic!("expected submenu, got {item:?}"),
        }
    }

    #[test]
    fn empty_menu_builds_without_handlers() {
        let built = build_menu(&[]).unwrap();

        assert!(built.menu.is_empty());
        assert!(built.handlers.is_empty());
    }

    fn invoke_callback(action: &MenuAction) {
        match action {
            MenuAction::Callback(handler) => handler.borrow_mut()(),
            MenuAction::Exit => panic!("expected button callback"),
        }
    }
}
