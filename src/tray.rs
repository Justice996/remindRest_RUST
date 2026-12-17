use crate::wake::Wake;
use std::sync::mpsc::{self, Receiver};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum Action {
    Show,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    pub messages: Receiver<Action>,
}

pub fn init(
    wake: &Wake,
    image: eframe::egui::IconData,
) -> Result<Tray, Box<dyn std::error::Error + Send + Sync>> {
    let menu = Menu::new();
    menu.append(&MenuItem::with_id("show", "显示窗口", true, None))?;
    menu.append(&MenuItem::with_id("quit", "退出程序", true, None))?;
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("RemindRest - 点击显示窗口")
        .with_icon(tray_icon::Icon::from_rgba(
            image.rgba,
            image.width,
            image.height,
        )?)
        .build()?;

    let (tx, messages) = mpsc::channel();
    let wake = wake.clone();
    let dispatch = move |action| {
        if tx.send(action).is_ok() {
            wake.notify();
        }
    };
    let menu_dispatch = dispatch.clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| match event.id().0.as_str() {
        "show" => menu_dispatch(Action::Show),
        "quit" => menu_dispatch(Action::Quit),
        _ => {}
    }));
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        ) {
            dispatch(Action::Show);
        }
    }));
    Ok(Tray {
        _icon: icon,
        messages,
    })
}
