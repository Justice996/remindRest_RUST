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

pub fn init(wake: &Wake) -> Result<Tray, Box<dyn std::error::Error + Send + Sync>> {
    let mut rgba = vec![0; 64 * 64 * 4];
    for (i, pixel) in rgba.chunks_exact_mut(4).enumerate() {
        let x = (i % 64) as i32 - 32;
        let y = (i / 64) as i32 - 32;
        if x * x + y * y <= 25 * 25 {
            pixel.copy_from_slice(&[255, 99, 71, 255]);
        }
    }

    let menu = Menu::new();
    menu.append(&MenuItem::with_id("show", "显示窗口", true, None))?;
    menu.append(&MenuItem::with_id("quit", "退出程序", true, None))?;
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("番茄钟助手 - 点击显示窗口")
        .with_icon(tray_icon::Icon::from_rgba(rgba, 64, 64)?)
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
