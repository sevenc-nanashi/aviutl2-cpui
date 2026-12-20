use cpui::{CursorIcon, Input, Key, KeyCode, Mods, Shortcut};
use std::{
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

#[derive(Default)]
pub struct Events {
    pub ime: bool,
    pub cursor: CursorIcon,
    surrogate: Option<u16>,
}

impl Events {
    pub fn handle(
        &mut self,
        hwnd: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
        scale: f32,
        input: &mut Input,
    ) -> bool {
        const WM_MOUSELEAVE: u32 = 0x02a3;
        unsafe {
            match msg {
                WM_SETCURSOR if l as u16 == HTCLIENT as u16 => {
                    let icon = match self.cursor {
                        CursorIcon::Pointer | CursorIcon::Grab | CursorIcon::Grabbing => IDC_HAND,
                        CursorIcon::Text => IDC_IBEAM,
                        CursorIcon::ResizeHorizontal => IDC_SIZEWE,
                        CursorIcon::ResizeVertical => IDC_SIZENS,
                        CursorIcon::NotAllowed => IDC_NO,
                        _ => IDC_ARROW,
                    };
                    SetCursor(LoadCursorW(null_mut(), icon));
                    return true;
                }
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN => {
                    if input.pointer.is_none() {
                        TrackMouseEvent(&mut TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            ..zeroed()
                        });
                    }
                    input.pointer =
                        Some((l as i16 as f32 / scale, (l >> 16) as i16 as f32 / scale));
                    match msg {
                        WM_LBUTTONDOWN => {
                            SetFocus(hwnd);
                            SetCapture(hwnd);
                            input.pressed = true;
                            input.down = true;
                        }
                        WM_LBUTTONUP => {
                            input.released = true;
                            input.down = false;
                            ReleaseCapture();
                        }
                        WM_RBUTTONDOWN => input.secondary = true,
                        _ => {}
                    }
                }
                WM_MOUSELEAVE => input.pointer = None,
                WM_CAPTURECHANGED if input.down => {
                    input.down = false;
                    input.cancel = true;
                }
                WM_MOUSEWHEEL => input.scroll -= (w >> 16) as i16 as f32 * 0.4,
                WM_MOUSEHWHEEL => input.scroll_x += (w >> 16) as i16 as f32 * 0.4,
                WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP => {
                    if !self.ime {
                        let parent = GetParent(hwnd);
                        if !parent.is_null() {
                            PostMessageW(parent, msg, w, l);
                        }
                    }
                    if matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN) {
                        key_down(input, w as u16);
                    }
                }
                WM_CHAR => {
                    let unit = w as u16;
                    if (0xd800..=0xdbff).contains(&unit) {
                        self.surrogate = Some(unit);
                    } else {
                        let units = self.surrogate.take().into_iter().chain([unit]);
                        input.text.extend(
                            char::decode_utf16(units)
                                .flatten()
                                .filter(|ch| !ch.is_control()),
                        );
                    }
                }
                WM_KILLFOCUS => {
                    self.surrogate = None;
                    input.shift = false;
                    input.command = false;
                    return true;
                }
                _ => return false,
            }
            input.shift = GetKeyState(VK_SHIFT as _) < 0;
            input.command = GetKeyState(VK_CONTROL as _) < 0;
        }
        true
    }
}

fn key_down(input: &mut Input, vk: u16) {
    let mods = unsafe {
        Mods {
            shift: GetKeyState(VK_SHIFT as _) < 0,
            ctrl: GetKeyState(VK_CONTROL as _) < 0,
            alt: GetKeyState(VK_MENU as _) < 0,
            cmd: false,
        }
    };
    let key = match vk {
        VK_0..=VK_9 | VK_A..=VK_Z => KeyCode::Char((vk as u8 as char).to_ascii_lowercase()),
        _ => KeyCode::Named(match vk {
            VK_BACK => Key::Backspace,
            VK_DELETE => Key::Delete,
            VK_LEFT => Key::Left,
            VK_RIGHT => Key::Right,
            VK_UP => Key::Up,
            VK_DOWN => Key::Down,
            VK_HOME => Key::Home,
            VK_END => Key::End,
            VK_RETURN => Key::Enter,
            VK_TAB => Key::Tab,
            VK_SPACE => Key::Space,
            VK_ESCAPE => Key::Escape,
            VK_PRIOR => Key::PageUp,
            VK_NEXT => Key::PageDown,
            VK_F1..=VK_F12 => [
                Key::F1,
                Key::F2,
                Key::F3,
                Key::F4,
                Key::F5,
                Key::F6,
                Key::F7,
                Key::F8,
                Key::F9,
                Key::F10,
                Key::F11,
                Key::F12,
            ][(vk - VK_F1) as usize],
            _ => return,
        }),
    };
    input.shortcuts.push(Shortcut { mods, key });
    match key {
        KeyCode::Named(Key::Left) if mods.ctrl => input.keys.push(Key::WordLeft),
        KeyCode::Named(Key::Right) if mods.ctrl => input.keys.push(Key::WordRight),
        KeyCode::Named(Key::Space) if mods.ctrl => (),
        KeyCode::Named(named) => input.keys.push(named),
        KeyCode::Char('a') if mods.ctrl => input.keys.push(Key::SelectAll),
        KeyCode::Char('x') if mods.ctrl => input.keys.push(Key::Cut),
        KeyCode::Char('c') if mods.ctrl => input.keys.push(Key::Copy),
        KeyCode::Char('v') if mods.ctrl => {
            if let Ok(text) = clipboard_win::get_clipboard_string() {
                input.text.push_str(&text);
            }
        }
        _ => (),
    }
}
