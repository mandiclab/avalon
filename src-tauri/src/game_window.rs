//! Finding the game's window among the desktop's, and knowing when there is
//! something to see in it, on Windows. Elsewhere there is nothing to find, and
//! avalon steps aside as soon as the game runs.

#[cfg(windows)]
pub use windows::*;

#[cfg(windows)]
mod windows {
    use std::{
        collections::{HashMap, HashSet},
        ffi::c_void,
        ptr,
        time::{Duration, Instant},
    };

    type Handle = *mut c_void;

    /// A window too small to be a game's (a splash or a notification) is passed over.
    const MIN_SIDE: i32 = 300;
    /// A window as wide and as high as this share of its screen is a game's. A
    /// smaller one may be, but is as likely a launcher that comes before it.
    const FULL: f64 = 0.85;
    /// A window that fills the screen and answers, but shows one plain colour
    /// for this long, is stepped aside for all the same: what some games draw
    /// cannot be seen from outside.
    const NO_PICTURE: Duration = Duration::from_secs(8);
    /// A smaller window that has been there for this long, with nothing bigger
    /// coming, is what the player is to see: a game in a window, or a launcher
    /// with something to press.
    const SMALL_STAYS: Duration = Duration::from_secs(10);

    /// Steam's own processes, avalon's and the publishers' launchers (which
    /// some games open first): their windows are never the game's.
    const NOT_THE_GAME: [&str; 12] = [
        "steam.exe",
        "steamwebhelper.exe",
        "gameoverlayui.exe",
        "gameoverlayui64.exe",
        "avalon.exe",
        "eadesktop.exe",
        "origin.exe",
        "upc.exe",
        "ubisoftconnect.exe",
        "epicgameslauncher.exe",
        "battle.net.exe",
        "rockstarservice.exe",
    ];

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    impl Rect {
        fn size(&self) -> (i32, i32) {
            (self.right - self.left, self.bottom - self.top)
        }
    }

    #[repr(C)]
    struct MonitorInfo {
        size: u32,
        monitor: Rect,
        work: Rect,
        flags: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct BitmapInfo {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bits: u16,
        compression: u32,
        image_size: u32,
        per_meter: [i32; 2],
        colours: [u32; 2],
        table: [u32; 1],
    }

    const GW_OWNER: u32 = 4;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: i32 = 0x80;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(callback: extern "system" fn(Handle, isize) -> i32, param: isize) -> i32;
        fn IsWindow(window: Handle) -> i32;
        fn IsWindowVisible(window: Handle) -> i32;
        fn IsIconic(window: Handle) -> i32;
        fn IsHungAppWindow(window: Handle) -> i32;
        fn GetWindow(window: Handle, command: u32) -> Handle;
        fn GetWindowLongW(window: Handle, index: i32) -> i32;
        fn GetWindowRect(window: Handle, rect: *mut Rect) -> i32;
        fn GetClientRect(window: Handle, rect: *mut Rect) -> i32;
        fn MonitorFromWindow(window: Handle, flags: u32) -> Handle;
        fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
        fn GetWindowThreadProcessId(window: Handle, process: *mut u32) -> u32;
        fn GetForegroundWindow() -> Handle;
        fn SetForegroundWindow(window: Handle) -> i32;
        fn BringWindowToTop(window: Handle) -> i32;
        fn AttachThreadInput(from: u32, to: u32, attach: i32) -> i32;
        fn PostMessageW(window: Handle, message: u32, wide: usize, long: isize) -> i32;
        fn SendMessageTimeoutW(
            window: Handle,
            message: u32,
            wide: usize,
            long: isize,
            flags: u32,
            milliseconds: u32,
            result: *mut usize,
        ) -> isize;
        fn GetDC(window: Handle) -> Handle;
        fn ReleaseDC(window: Handle, dc: Handle) -> i32;
        fn PrintWindow(window: Handle, dc: Handle, flags: u32) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateCompatibleDC(dc: Handle) -> Handle;
        fn CreateCompatibleBitmap(dc: Handle, width: i32, height: i32) -> Handle;
        fn SelectObject(dc: Handle, object: Handle) -> Handle;
        fn DeleteObject(object: Handle) -> i32;
        fn DeleteDC(dc: Handle) -> i32;
        fn SetStretchBltMode(dc: Handle, mode: i32) -> i32;
        fn StretchBlt(
            to: Handle,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            from: Handle,
            from_x: i32,
            from_y: i32,
            from_width: i32,
            from_height: i32,
            operation: u32,
        ) -> i32;
        fn GetDIBits(
            dc: Handle,
            bitmap: Handle,
            start: u32,
            lines: u32,
            bits: *mut c_void,
            info: *mut BitmapInfo,
            usage: u32,
        ) -> i32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHQueryUserNotificationState(state: *mut i32) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
        fn GetSystemTimeAsFileTime(time: *mut u64);
        fn GetProcessTimes(
            process: Handle,
            created: *mut u64,
            exited: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
        ) -> i32;
        fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
        fn OpenProcess(access: u32, inherit: i32, id: u32) -> Handle;
        fn QueryFullProcessImageNameW(
            process: Handle,
            flags: u32,
            name: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    /// A window to step aside for.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Found {
        pub window: usize,
        /// It fills the screen. A smaller one may only be what comes before the game.
        pub full: bool,
    }

    /// Looks for the window of a game that is being started.
    pub struct Search {
        /// The windows there were before: the game's is not among them.
        before: HashSet<usize>,
        /// When it was started (a FILETIME): a program older than that is not the game.
        started: u64,
        /// The windows that may be the game's, since when each answers.
        since: HashMap<usize, Instant>,
    }

    impl Search {
        /// To be made before the game is started.
        pub fn new() -> Self {
            let mut started = 0;
            // SAFETY: a valid place for the time; FILETIME is two u32 in the order of one u64.
            unsafe { GetSystemTimeAsFileTime(&mut started) };
            Self {
                before: all().into_iter().collect(),
                started,
                since: HashMap::new(),
            }
        }

        /// Something that may be the game's window is there, whether or not it
        /// shows anything yet.
        pub fn sees_any(&self) -> bool {
            !self.since.is_empty()
        }

        /// The window to step aside for, once there is something to see in it.
        /// One that fills the screen is given the front as soon as it is there,
        /// behind avalon, which stays on top: some games draw only with it.
        pub fn look(&mut self) -> Option<Found> {
            let windows: Vec<_> = all()
                .into_iter()
                .filter(|window| !self.before.contains(window))
                .filter(|&window| may_be_a_game(window as Handle, self.started))
                .collect();
            self.since.retain(|window, _| windows.contains(window));
            let (full, small): (Vec<_>, Vec<_>) = windows
                .into_iter()
                .partition(|&window| fills_the_screen(window as Handle));

            for &window in &full {
                if !answers(window as Handle) {
                    continue;
                }
                let since = *self.since.entry(window).or_insert_with(|| {
                    bring_forward(window);
                    Instant::now()
                });
                if owns_the_screen(window as Handle)
                    || shows_something(window as Handle)
                    || since.elapsed() > NO_PICTURE
                {
                    return Some(Found { window, full: true });
                }
            }
            for &window in &small {
                if !answers(window as Handle) {
                    continue;
                }
                let since = *self.since.entry(window).or_insert_with(Instant::now);
                if full.is_empty() && since.elapsed() > SMALL_STAYS {
                    return Some(Found {
                        window,
                        full: false,
                    });
                }
            }
            None
        }
    }

    extern "system" fn collect(window: Handle, list: isize) -> i32 {
        // SAFETY: `list` is the Vec passed to EnumWindows below, alive for the whole call.
        let list = unsafe { &mut *(list as *mut Vec<usize>) };
        list.push(window as usize);
        1
    }

    fn all() -> Vec<usize> {
        let mut list: Vec<usize> = Vec::new();
        // SAFETY: the callback only pushes into `list`, which outlives the call.
        unsafe { EnumWindows(collect, &mut list as *mut Vec<usize> as isize) };
        list
    }

    /// Shown, on its own (no owner, not a tool window), big enough, of a program
    /// that was started since, and not Steam's, avalon's or a known launcher's.
    fn may_be_a_game(window: Handle, started: u64) -> bool {
        // SAFETY: plain queries on a window handle; a stale handle only makes them fail.
        unsafe {
            if IsWindowVisible(window) == 0
                || IsIconic(window) != 0
                || !GetWindow(window, GW_OWNER).is_null()
                || GetWindowLongW(window, GWL_EXSTYLE) & WS_EX_TOOLWINDOW != 0
            {
                return false;
            }
        }
        let (width, height) = rect_of(window).size();
        if width < MIN_SIDE || height < MIN_SIDE {
            return false;
        }
        let Some(program) = program(process_of(window as usize)) else {
            return true;
        };
        program.created >= started
            && !NOT_THE_GAME
                .iter()
                .any(|not| program.name.eq_ignore_ascii_case(not))
    }

    fn rect_of(window: Handle) -> Rect {
        let mut rect = Rect::default();
        // SAFETY: a valid place for the rectangle; a stale handle only makes it fail.
        unsafe { GetWindowRect(window, &mut rect) };
        rect
    }

    fn fills_the_screen(window: Handle) -> bool {
        const NEAREST: u32 = 2;
        let mut info = MonitorInfo {
            size: size_of::<MonitorInfo>() as u32,
            monitor: Rect::default(),
            work: Rect::default(),
            flags: 0,
        };
        // SAFETY: `info` says its own size and outlives the call.
        unsafe { GetMonitorInfoW(MonitorFromWindow(window, NEAREST), &mut info) };
        let (width, height) = rect_of(window).size();
        let (screen_width, screen_height) = info.monitor.size();
        f64::from(width) >= f64::from(screen_width) * FULL
            && f64::from(height) >= f64::from(screen_height) * FULL
    }

    /// It answers messages: a game still loading often does not, and what is on
    /// the screen then stands still.
    fn answers(window: Handle) -> bool {
        const WM_NULL: u32 = 0;
        const SMTO_ABORTIFHUNG: u32 = 2;
        const PATIENCE_MS: u32 = 150;
        let mut result = 0;
        // SAFETY: a message that does nothing; a stale handle only makes it fail.
        unsafe {
            IsHungAppWindow(window) == 0
                && SendMessageTimeoutW(
                    window,
                    WM_NULL,
                    0,
                    0,
                    SMTO_ABORTIFHUNG,
                    PATIENCE_MS,
                    &mut result,
                ) != 0
        }
    }

    /// It has the whole screen to itself (exclusive full screen): it is what is seen already.
    fn owns_the_screen(window: Handle) -> bool {
        const RUNNING_D3D_FULL_SCREEN: i32 = 3;
        let mut state = 0;
        // SAFETY: a valid place for the answer.
        unsafe {
            SHQueryUserNotificationState(&mut state) == 0
                && state == RUNNING_D3D_FULL_SCREEN
                && GetForegroundWindow() == window
        }
    }

    /// There is a picture in it, not one plain colour. Looked at small, also
    /// while avalon covers it.
    fn shows_something(window: Handle) -> bool {
        const CLIENT_ONLY_AS_DRAWN: u32 = 1 | 2;
        const HALFTONE: i32 = 4;
        const SRCCOPY: u32 = 0x00CC_0020;
        const WIDTH: i32 = 48;
        const HEIGHT: i32 = 27;
        /// Lighter than the darkest part by this much (0 to 255) is a picture.
        const APART: u8 = 12;

        let mut rect = Rect::default();
        let mut pixels = [0u8; (WIDTH * HEIGHT * 4) as usize];
        // SAFETY: every object made here is let go again below, and the buffer
        // is as big as the picture asked for.
        unsafe {
            GetClientRect(window, &mut rect);
            let (width, height) = rect.size();
            if width <= 0 || height <= 0 {
                return false;
            }
            let screen = GetDC(ptr::null_mut());
            let (whole_dc, small_dc) = (CreateCompatibleDC(screen), CreateCompatibleDC(screen));
            let whole = CreateCompatibleBitmap(screen, width, height);
            let small = CreateCompatibleBitmap(screen, WIDTH, HEIGHT);
            let (whole_was, small_was) =
                (SelectObject(whole_dc, whole), SelectObject(small_dc, small));
            let drawn = PrintWindow(window, whole_dc, CLIENT_ONLY_AS_DRAWN) != 0;
            SetStretchBltMode(small_dc, HALFTONE);
            StretchBlt(
                small_dc, 0, 0, WIDTH, HEIGHT, whole_dc, 0, 0, width, height, SRCCOPY,
            );
            SelectObject(whole_dc, whole_was);
            SelectObject(small_dc, small_was);
            let mut info = BitmapInfo {
                size: 40,
                width: WIDTH,
                height: HEIGHT,
                planes: 1,
                bits: 32,
                ..BitmapInfo::default()
            };
            let read = GetDIBits(
                small_dc,
                small,
                0,
                HEIGHT as u32,
                pixels.as_mut_ptr().cast(),
                &mut info,
                0,
            );
            DeleteObject(whole);
            DeleteObject(small);
            DeleteDC(whole_dc);
            DeleteDC(small_dc);
            ReleaseDC(ptr::null_mut(), screen);
            if !drawn || read == 0 {
                return false;
            }
        }
        (0..3).any(|channel| {
            let values = pixels.iter().skip(channel).step_by(4);
            let least = values.clone().min().copied().unwrap_or(0);
            let most = values.max().copied().unwrap_or(0);
            most - least >= APART
        })
    }

    struct Program {
        /// The file name.
        name: String,
        /// When it was started (a FILETIME).
        created: u64,
    }

    /// A process's program, if it can be asked.
    fn program(id: u32) -> Option<Program> {
        // SAFETY: the handle is checked before use and closed after it.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
            if process.is_null() {
                return None;
            }
            let mut buffer = [0u16; 1024];
            let mut size = buffer.len() as u32;
            let named = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut size) != 0;
            let mut times = [0u64; 4];
            let [created, exited, kernel, user] = &mut times;
            let timed = GetProcessTimes(process, created, exited, kernel, user) != 0;
            CloseHandle(process);
            if !named || !timed {
                return None;
            }
            let path = String::from_utf16_lossy(&buffer[..size as usize]);
            Some(Program {
                name: path.rsplit(['\\', '/']).next()?.to_owned(),
                created: times[0],
            })
        }
    }

    /// The process a window belongs to (0 if it cannot be told).
    pub fn process_of(window: usize) -> u32 {
        let mut process = 0;
        // SAFETY: a plain query on a window handle; a stale one only makes it fail.
        unsafe { GetWindowThreadProcessId(window as Handle, &mut process) };
        process
    }

    /// Whether a process is still running.
    pub fn alive(process: u32) -> bool {
        const SYNCHRONIZE: u32 = 0x0010_0000;
        const WAIT_TIMEOUT: u32 = 0x102;
        // SAFETY: the handle is checked before use and closed after it.
        unsafe {
            let handle = OpenProcess(SYNCHRONIZE, 0, process);
            if handle.is_null() {
                return false;
            }
            let running = WaitForSingleObject(handle, 0) == WAIT_TIMEOUT;
            CloseHandle(handle);
            running
        }
    }

    /// Asks a window to close; false if it is not there (any more).
    pub fn close(window: usize) -> bool {
        const WM_CLOSE: u32 = 0x0010;
        // SAFETY: a window handle found above; a stale one only makes the call fail.
        unsafe { PostMessageW(window as Handle, WM_CLOSE, 0, 0) != 0 }
    }

    /// Gives a window the front. Windows only lets the program in front pass it
    /// on; when that is neither avalon nor the window itself (a launcher has
    /// just opened), avalon joins that program's input for the moment of asking.
    pub fn bring_forward(window: usize) {
        let window = window as Handle;
        // SAFETY: plain calls on window handles, which fail on stale ones; the
        // input that is joined is left again at once.
        unsafe {
            let front = GetForegroundWindow();
            if IsWindow(window) == 0 || front == window || SetForegroundWindow(window) != 0 {
                return;
            }
            let here = GetCurrentThreadId();
            let there = GetWindowThreadProcessId(front, ptr::null_mut());
            let joined = there != 0
                && there != here
                // One that hangs would have avalon hang with it.
                && IsHungAppWindow(front) == 0
                && AttachThreadInput(here, there, 1) != 0;
            BringWindowToTop(window);
            SetForegroundWindow(window);
            if joined {
                AttachThreadInput(here, there, 0);
            }
        }
    }
}

#[cfg(not(windows))]
pub use elsewhere::*;

#[cfg(not(windows))]
mod elsewhere {
    #[derive(Clone, Copy)]
    pub struct Found {
        pub window: usize,
        pub full: bool,
    }

    pub struct Search;

    impl Search {
        pub fn new() -> Self {
            Self
        }

        pub fn sees_any(&self) -> bool {
            true
        }

        /// Nothing to look for: the game counts as up at once.
        pub fn look(&mut self) -> Option<Found> {
            Some(Found {
                window: 0,
                full: true,
            })
        }
    }

    pub fn bring_forward(_window: usize) {}

    pub fn close(_window: usize) -> bool {
        false
    }

    pub fn process_of(_window: usize) -> u32 {
        0
    }

    pub fn alive(_process: u32) -> bool {
        false
    }
}
