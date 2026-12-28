use std::sync::mpsc::Sender;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ask {
    Open,
    Play,
    Quit,
}

fn ents(playi_2: bool) -> Vec<(Ask, &'static str)> {
    let mut ou = vec![(Ask::Open, tr!("Open ivey")), (Ask::Play, tr!("Play")), (Ask::Quit, tr!("Quit"))];
    ou.retain(|(aa, _)| !playi_2 || *aa != Ask::Play);
      ou
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use ksni::blocking::{Handle, TrayMethods};
    use ksni::menu::{MenuItem, StandardItem};

    struct Item {
        tx: Sender<Ask>,
        icon: Vec<ksni::Icon>,
        playing: bool,
    }

    impl ksni::Tray for Item {
        fn id(&self) -> String {
            "ivey".into()
        }
        fn title(&self) -> String {
            "ivey".into()
        }
        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            self.icon.clone()
        }
        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip { title: "ivey".into(), ..Default::default() }
        }
        fn activate(&mut self, _: i32, _: i32) {
            let _ = self.tx.send(Ask::Open);
        }
        fn menu(&self) -> Vec<MenuItem<Self>> {
            let item = |(ask_tmp, t): (Ask, &str)| {
                let acti = Box::new(move |item: &mut Self| {
                    let _ = item.tx.send(ask_tmp);
                });
                StandardItem { label: t.into(), activate: acti, ..Default::default() }.into()
            };
            ents(self.playing).into_iter().map(item).collect()
        }
    }

    pub struct Tray(Handle<Item>);

    impl Tray {
        pub fn new(tx: Sender<Ask>) -> Option<Self> {
            let icn3 = [22, 48].map(|size| {
                let mut data = super::pic3(size).into_raw();
                data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.rotate_right(1));
                ksni::Icon { width: size as i32, height: size as i32, data }
            });
              Item { tx, icon: icn3.into(), playing: false }.spawn().ok().map(Self)
        }
        pub fn plng(&self, bb: bool) {
            self.0.update(|items1| items1.playing = bb);
        }
    }

    impl Drop for Tray {
        fn drop(&mut self) {
            self.0.shutdown().wait();
        }
    }
}

#[cfg(target_os = "linux")]
fn pic3(sz: u32) -> image::RgbaImage {
    let icn = image::load_from_memory(include_bytes!("../assets/icon.png")).unwrap_or_default();
    icn.resize_exact(sz, sz, image::imageops::FilterType::Lanczos3).into_rgba8()
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Mutex, mpsc};
      use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};

    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
    use windows::Win32::UI::WindowsAndMessaging::*;

    use windows::core::{HSTRING, PCWSTR, w};

    const CLICKED: u32 = WM_APP + 1;

    static SENDER: Mutex<Option<Sender<Ask>>> = Mutex::new(None);
    static PLAYING: AtomicBool = AtomicBool::new(false);
    static DOUBLE: AtomicBool = AtomicBool::new(false);
    static TASKBAR: AtomicU32 = AtomicU32::new(0);

    pub struct Tray(isize);

    fn send(ask: Ask) {
        if let Ok(sndr) =   SENDER.lock()
            && let Some(tx) = &*sndr
        {
            let _ = tx.send(ask);
        }
    }

    fn icon(window_val: HWND) -> NOTIFYICONDATAW {
        let mut data3 = NOTIFYICONDATAW   {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window_val,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: CLICKED,
            ..Default::default()
        };

        unsafe {
            let (width_x, height) =  (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
            let mdl = GetModuleHandleW(None).ok().map(Into::into);
            if let Ok(h) = LoadImageW(mdl, PCWSTR(1 as _), IMAGE_ICON, width_x, height,  LR_SHARED) {
                data3.hIcon = HICON(h.0);
            }
        }
        for (to, frm) in data3.szTip.iter_mut().zip("ivey".encode_utf16()) {
            *to = frm;
        }
        data3
    }

    fn add(window: HWND) -> bool {
        unsafe { Shell_NotifyIconW(NIM_ADD, &icon(window)).as_bool() }
    }

    fn menu(window: HWND) {
        unsafe {
            let Ok(new_menu) = CreatePopupMenu() else { return };
            let entries = ents(PLAYING.load(Ordering::Relaxed));
            for (i, (_, lb)) in entries.iter().enumerate() {
                let _ =   AppendMenuW(new_menu, MF_STRING, i + 1, &HSTRING::from(*lb));
            }
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            let _ = SetForegroundWindow(window);
            let flgs = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
            let chsn = TrackPopupMenu(new_menu, flgs,  at.x, at.y, None, window, None).0;
            let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(new_menu);
            if let Some((a, _)) = usize::try_from(chsn - 1).ok().and_then(|i| entries.get(i)) {
                send(*a);
            }
        }
    }

    unsafe extern   "system" fn prcdr(x: HWND, messa: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match messa {
            CLICKED => match l.0 as u32 {
                WM_LBUTTONDBLCLK => DOUBLE.store(true, Ordering::Relaxed),
                WM_LBUTTONUP if !DOUBLE.swap(false, Ordering::Relaxed) => send(Ask::Open),
                WM_RBUTTONUP => menu(x),
                _ => {}
            },
            WM_ENDSESSION if w.0 == 0 => {}
            WM_CLOSE | WM_ENDSESSION => {
                let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &icon(x)) };
                send(Ask::Quit);
                if messa == WM_CLOSE {
                    unsafe { PostQuitMessage(0) };
                }
            }
            messa if messa == TASKBAR.load(Ordering::Relaxed) && messa != 0 => {
                add(x);
            }
            _ => return unsafe { DefWindowProcW(x, messa, w, l) },
        }
        LRESULT(0)
    }

    fn wnd() -> windows::core::Result<HWND> {
          unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let module = GetModuleHandleW(None)?.into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(prcdr),
                hInstance: module,
                lpszClassName: w!("ivey tray"),
                ..Default::default()
            };
            RegisterClassW(&class);
            // later
            TASKBAR.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("ivey tray"),
                w!("ivey"),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(module),
                None,
            )
        }
    }

    impl Tray {
        pub fn new(tx: Sender<Ask>) -> Option<Self> {
            *SENDER.lock().ok()? = Some(tx);
            let (rdy, a) = mpsc::channel();
            std::thread::spawn(move || {
                let made = wnd().ok().filter(|window| add(*window));
                let _ = rdy.send(made.map(|window| window.0 as isize));
                if made.is_none() {
                    return;
                }
                let mut messs1 = MSG::default();


                unsafe {
                    while GetMessageW(&mut messs1, None, 0, 0).0 > 0 {
                        DispatchMessageW(&messs1);
                    }
                }
            });
            a.recv().ok().flatten().map(Self)
        }
        pub fn plng(&self, playi2: bool) {
            PLAYING.store(playi2, Ordering::Relaxed);
        }
    }

    impl Drop for Tray {

        fn drop(&mut self) {
            let w = HWND(self.0 as _);

            unsafe {
                let _ =  Shell_NotifyIconW(NIM_DELETE, &icon(w));
                let _ = PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod system {
    use super::*;

    pub struct Tray;

    impl Tray {
        pub fn new(_: Sender<Ask>) -> Option<Self> {
            None
        }
        pub fn playing(&self, _: bool) {
            let _ = ents(true);
        }
    }
}

pub use system::Tray;

