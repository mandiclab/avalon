//! The pages of the browser on Windows: a black window under avalon's, and in it
//! the web engine (WebView2). Links that open a window of their own come on top
//! of the page they were on, and go when they are left.
//!
//! What plays is not lost: a page that plays stays under another site opened
//! from it, and when the browser is left it goes on, its window hidden. So does
//! any page the user keeps for later; it sleeps until it is gone back to, and
//! costs only the memory it stands in. Of all the pages only the last to begin
//! is heard.
//!
//! The pages never have the focus of the system: what is pressed and typed
//! reaches them through the engine's own protocol for it (DevTools' `Input`),
//! where it counts as the real thing, and they are told they are in front. What
//! is scrolled comes as from a wheel (`stage.rs`).
//!
//! All of it lives on the main thread, as the engine asks. Nothing is borrowed
//! while the engine is called: it may call back at once.

use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::DirectComposition::IDCompositionVisual,
        UI::WindowsAndMessaging::{
            DestroyWindow, GetClientRect, SPI_GETWHEELSCROLLCHARS, SPI_GETWHEELSCROLLLINES,
            SYSTEM_PARAMETERS_INFO_ACTION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ShowCursor,
            SystemParametersInfoW,
        },
    },
    core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR},
};

use super::{
    Go, Hush, Key, LABEL, Leave, Mouse, MouseKind, Order, PageState, Playing, Tab, Target,
    stage::Stage, ublock::Ublock,
};
use crate::{
    commands::{CommandError, CommandResult},
    layers::{Under, hide_under, make_under, show_under},
};

type Com<T = ()> = windows::core::Result<T>;
// The engine's own `Result` came in with the rest of it.
type Result<T, E> = std::result::Result<T, E>;

/// The page is wholly covered by avalon's window, if a see-through one, and
/// would be taken for hidden and stop being drawn. Films start by themselves.
const ENGINE_ARGS: &str = "--disable-features=CalculateNativeWinOcclusion,msWebOOUI,msPdfOOUI \
                           --autoplay-policy=no-user-gesture-required";
/// YouTube has a page for televisions and consoles, and gives it only to them:
/// anything else is sent to the usual one. As this one it has films up to 4K.
const TV_AGENT: &str = "Mozilla/5.0 (PS4; Leanback Shell) Cobalt/26.lts.0-qa; compatible;";
const PAGE_SCRIPT: &str = include_str!("page.js");
/// Run among uBlock Origin's own files: true once its scripts are in place for
/// the pages to come, false if they are not in five seconds.
const SHIELD_UP: &str = "new Promise((done) => {
    const late = Date.now() + 5000;
    const look = async () => {
        const scripts = await chrome.scripting.getRegisteredContentScripts();
        if (scripts.length || Date.now() > late) done(scripts.length > 0);
        else setTimeout(look, 30);
    };
    look();
})";
/// Windows opened over one another; from then on links open in the one on top.
const MOST_PAGES: usize = 8;
/// Pages kept for later; for one more, the one kept the longest goes.
const MOST_KEPT: usize = 5;
/// A page out of sight sleeps once it has been silent this long: between two
/// films of a row, or before the next begins by itself, there is less.
const SLEEPS_AFTER: Duration = Duration::from_secs(30);
const BLACK: COREWEBVIEW2_COLOR = COREWEBVIEW2_COLOR {
    A: 255,
    R: 0,
    G: 0,
    B: 0,
};

struct Browser {
    app: AppHandle,
    frame: HWND,
    stage: Rc<Stage>,
    engine: Option<ICoreWebView2Environment>,
    /// The last one is on top.
    pages: Vec<Page>,
    /// Sees uBlock Origin come up, before the first page is asked for. Never shown.
    lookout: Option<ICoreWebView2Controller>,
    /// The strip of the window the pages have.
    top: i32,
    bottom: i32,
    zoom: f64,
    wheel: Wheel,
    question: Option<Question>,
    last_id: u32,
    /// uBlock Origin came up.
    shielded: bool,
    /// It was left with pages that stay: nothing of it is seen.
    hidden: bool,
    /// The engine has fallen over: there is nothing to keep.
    dead: bool,
    /// Why what plays out of sight is silent now, and the page that is to go on after.
    hushed: Vec<Hush>,
    resumes: Option<u32>,
    /// avalon knows of something that plays, and of tabs.
    told_playing: bool,
    told_tabs: bool,
}

impl Browser {
    fn front(&self) -> Option<&Page> {
        self.pages.last().filter(|_| !self.hidden)
    }

    /// The page that plays, or was the last to, while it is not the one in front.
    fn heard(&self) -> Option<&Page> {
        let front = self.front().map(|page| page.id);
        self.pages
            .iter()
            .filter(|page| Some(page.id) != front && page.media.is_some())
            .max_by_key(|page| (page.plays(), page.began_at))
    }
}

#[derive(Clone)]
struct Page {
    id: u32,
    controller: ICoreWebView2Controller,
    /// Where it is drawn.
    spot: IDCompositionVisual,
    view: ICoreWebView2,
    /// The pages within the page (a player, a sign-in).
    frames: Vec<ICoreWebView2Frame2>,
    loading: bool,
    failed: bool,
    /// It is there as a television.
    tv: bool,
    /// What it says it is anywhere else.
    agent: String,
    /// It was opened from avalon while others stayed: going back from it leaves the browser.
    base: bool,
    /// The user keeps it for later, whether it plays or not.
    saved: bool,
    /// It has stayed out of sight before, where avalon shows it as a tab.
    tab: bool,
    asleep: bool,
    /// When it was last heard of, or asked for something.
    stirred_at: Instant,
    /// What it plays, when it said so, and when it last began.
    media: Option<Media>,
    media_at: Instant,
    began_at: Option<Instant>,
}

impl Page {
    fn plays(&self) -> bool {
        self.media.as_ref().is_some_and(|media| media.playing)
    }

    /// Kept for later as it is.
    fn waits(&self) -> bool {
        self.saved && !self.plays()
    }
}

/// A film or a song, as the page tells of it.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Media {
    playing: bool,
    title: String,
    artist: String,
    picture: String,
    position: f64,
    duration: f64,
    volume: f64,
    can_next: bool,
    can_previous: bool,
}

/// A page waits for a yes or a no.
struct Question {
    args: ICoreWebView2ScriptDialogOpeningEventArgs,
    deferral: ICoreWebView2Deferral,
}

/// What page.js tells.
#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Told {
    /// A field was chosen to type into; `lines`: more than one of them.
    Field {
        lines: bool,
    },
    NoField,
    /// It has no search of its own to go to.
    NoSearch,
    List {
        options: Vec<Choice>,
        chosen: i32,
    },
    Cursor {
        shape: String,
    },
    Media(Media),
    /// A television's page is done with: it was gone back from on its first screen.
    Close,
}

#[derive(Clone, Deserialize, Serialize)]
struct Choice {
    label: String,
    off: bool,
}

thread_local! {
    static BROWSER: RefCell<Option<Browser>> = const { RefCell::new(None) };
}

fn with<T>(task: impl FnOnce(&mut Browser) -> T) -> Option<T> {
    BROWSER.with_borrow_mut(|browser| browser.as_mut().map(task))
}

fn page_of(id: u32) -> Option<Page> {
    with(|browser| browser.pages.iter().find(|page| page.id == id).cloned()).flatten()
}

fn top_page() -> Option<Page> {
    with(|browser| browser.pages.last().cloned()).flatten()
}

fn emit<T: Serialize + Clone>(event: &str, payload: T) {
    if let Some(app) = with(|browser| browser.app.clone()) {
        let _ = app.emit_to(LABEL, event, payload);
    }
}

/// Every page opens in avalon.
pub fn elsewhere(_url: &str) -> bool {
    false
}

/// uBlock Origin's folder, fetched first if need be. Blocking.
pub fn shield(dir: &Path) -> Result<PathBuf, String> {
    Ublock::new(dir.join("ublock")).ready()
}

/// Puts the window of the pages right behind avalon's and opens `target` in it. If
/// pages stayed out of sight, it is that window again.
pub fn begin(
    app: &AppHandle,
    dir: &Path,
    shield: Option<PathBuf>,
    target: &Target,
    top: i32,
) -> CommandResult<()> {
    if !is_web(&target.url) {
        return Err(CommandError::from("This is not a web page".to_owned()));
    }
    let opened = if with(|browser| browser.hidden && !browser.dead).unwrap_or(false) {
        come_back(app, target, top)
    } else {
        end();
        start(app, dir, shield, &target.url, top)
    };
    opened.map_err(|e| CommandError::from(e.message()))
}

/// The browser is seen again: with the tab that was asked for, or else with a new
/// page over those that stayed.
fn come_back(app: &AppHandle, target: &Target, top: i32) -> Com {
    let Some((frame, shielded)) = with(|browser| (browser.frame, browser.shielded)) else {
        return Ok(());
    };
    let height = show_under(app, LABEL, frame)?;
    with(|browser| {
        (browser.top, browser.bottom) = (top, height);
        browser.hidden = false;
        browser.hushed.clear();
        browser.resumes = None;
    });
    show_pointer(false);
    emit("browser-shield", shielded);
    match target.tab.and_then(page_of) {
        Some(page) => raise(page.id),
        None => {
            let to = target.url.clone();
            open_page(None, true, move |page| {
                visit_in(page.id, &to);
                Ok(())
            })?;
        }
    }
    tell_playing();
    Ok(())
}

/// Which of these pages `url` leads to: the very one, or else the last one of
/// its site. A page that waits for later is not taken elsewhere.
fn there<'a>(pages: &'a [Page], url: &str) -> Option<&'a Page> {
    let mut latest = pages
        .iter()
        .rev()
        .filter(|page| page.saved || page.media.is_some());
    latest
        .clone()
        .find(|page| address(page) == url)
        .or_else(|| {
            latest.find(|page| {
                let now = address(page);
                same_site(&now, url) && !(page.waits() && leads_on(url, &now))
            })
        })
}

fn start(app: &AppHandle, dir: &Path, shield: Option<PathBuf>, url: &str, top: i32) -> Com {
    let Under { window, height } = make_under(app, LABEL)?;
    let stage = Rc::new(Stage::new(window)?);
    BROWSER.set(Some(Browser {
        app: app.clone(),
        frame: window,
        stage,
        engine: None,
        pages: Vec::new(),
        lookout: None,
        top,
        bottom: height,
        zoom: 1.0,
        wheel: Wheel::new(),
        question: None,
        last_id: 0,
        shielded: false,
        hidden: false,
        dead: false,
        hushed: Vec::new(),
        resumes: None,
        told_playing: false,
        told_tabs: false,
    }));
    show_pointer(false);

    let options = CoreWebView2EnvironmentOptions::default();
    let url = url.to_owned();
    unsafe {
        options.set_additional_browser_arguments(ENGINE_ARGS.to_owned());
        options.set_are_browser_extensions_enabled(true);
        options.set_scroll_bar_style(COREWEBVIEW2_SCROLLBAR_STYLE_FLUENT_OVERLAY);
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &HSTRING::from(profile(dir).as_path()),
            &ICoreWebView2EnvironmentOptions::from(options),
            &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
                move |made, engine| {
                    let Some(engine) = made.ok().and(engine) else {
                        gone();
                        return Ok(());
                    };
                    with(|browser| browser.engine = Some(engine));
                    open_page(None, false, move |page| first_page(page, shield, url))
                },
            )),
        )
    }
}

/// uBlock Origin is in, and at work, before the first page is asked for. That it
/// was added is not enough: the engine then forgets the scripts it had, and it
/// puts them back a moment later. A page that came first would go without them,
/// and YouTube, which never loads itself anew, would show ads until it is left.
fn first_page(page: &Page, shield: Option<PathBuf>, url: String) -> Com {
    let (id, view) = (page.id, page.view.clone());
    let Some(shield) = shield else {
        visit_in(id, &url);
        return Ok(());
    };
    let profile: ICoreWebView2Profile7 =
        unsafe { view.cast::<ICoreWebView2_13>()?.Profile()?.cast()? };
    let open: Rc<dyn Fn(bool)> = Rc::new(move |shielded| {
        // Left meanwhile, or left and opened again.
        if !with(|browser| browser.pages.iter().any(|page| page.view == view)).unwrap_or(false) {
            return;
        }
        with(|browser| browser.shielded = shielded);
        emit("browser-shield", shielded);
        visit_in(id, &url);
        dismiss_lookout();
    });
    unsafe {
        profile.AddBrowserExtension(
            &HSTRING::from(shield.as_path()),
            &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |added, shield| {
                let looking = added.and_then(|()| {
                    let shield = shield.ok_or_else(windows::core::Error::empty)?;
                    look_out(&shield, open.clone())
                });
                if looking.is_err() {
                    open(false);
                }
                Ok(())
            })),
        )
    }
}

/// In a moment: it may be the one speaking now, and the engine hangs when a page
/// is closed from within its own answer.
fn dismiss_lookout() {
    soon(|| {
        if let Some(lookout) = with(|browser| browser.lookout.take()).flatten() {
            let _ = unsafe { lookout.Close() };
        }
    });
}

/// Once the engine is done with what it is telling now.
fn soon(task: impl FnOnce() + Send + 'static) {
    let Some(app) = with(|browser| browser.app.clone()) else {
        return;
    };
    thread::spawn(move || app.run_on_main_thread(task));
}

/// Tells `then` whether uBlock Origin came up. Only its own files may ask the
/// engine about it, so one of them is opened, out of sight.
fn look_out(shield: &ICoreWebView2BrowserExtension, then: Rc<dyn Fn(bool)>) -> Com {
    let mut id = PWSTR::null();
    unsafe { shield.Id(&mut id)? };
    let file = format!("chrome-extension://{}/manifest.json", take_pwstr(id));
    let Some((Some(engine), frame)) = with(|browser| (browser.engine.clone(), browser.frame))
    else {
        return Ok(());
    };
    let made =
        CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
            let asked = made.and_then(|()| {
                let controller = controller.ok_or_else(windows::core::Error::empty)?;
                let view = unsafe { controller.CoreWebView2()? };
                if with(|browser| browser.lookout = Some(controller.clone())).is_none() {
                    return unsafe { controller.Close() };
                }
                ask_when_there(&view, &file, then.clone())
            });
            if asked.is_err() {
                then(false);
            }
            Ok(())
        }));
    unsafe { engine.CreateCoreWebView2Controller(frame, &made) }
}

fn ask_when_there(view: &ICoreWebView2, file: &str, then: Rc<dyn Fn(bool)>) -> Com {
    let mut token = 0;
    unsafe {
        view.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |view, _| {
                let Some(view) = view else { return Ok(()) };
                let then = then.clone();
                view.CallDevToolsProtocolMethod(
                    &HSTRING::from("Runtime.evaluate"),
                    &HSTRING::from(
                        json!({
                            "expression": SHIELD_UP,
                            "awaitPromise": true,
                            "returnByValue": true,
                        })
                        .to_string(),
                    ),
                    &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                        move |_, answer| {
                            let answer: Value = serde_json::from_str(&answer).unwrap_or_default();
                            then(answer["result"]["value"] == true);
                            Ok(())
                        },
                    )),
                )
            })),
            &mut token,
        )?;
    }
    navigate(view, file)
}

fn profile(dir: &Path) -> PathBuf {
    dir.join("profile")
}

/// Makes a page on top of the others. For a window a page opens itself, `asked`
/// is what it asked with: the new page is then that window. `base`: see `Page`.
fn open_page(
    asked: Option<(
        ICoreWebView2NewWindowRequestedEventArgs,
        ICoreWebView2Deferral,
    )>,
    base: bool,
    ready: impl FnOnce(&Page) -> Com + 'static,
) -> Com {
    let Some((Some(engine), frame)) = with(|browser| (browser.engine.clone(), browser.frame))
    else {
        return Ok(());
    };
    let made = CreateCoreWebView2CompositionControllerCompletedHandler::create(Box::new(
        move |made, controller| {
            let opened = made.and_then(|()| {
                let controller = controller.ok_or_else(windows::core::Error::empty)?;
                let Some(page) = add_page(controller, base, asked.is_some())? else {
                    return Ok(());
                };
                if let Some((args, _)) = &asked {
                    unsafe { args.SetNewWindow(&page.view)? };
                }
                ready(&page)
            });
            if let Some((args, deferral)) = &asked {
                unsafe {
                    args.SetHandled(true)?;
                    deferral.Complete()?;
                }
            } else if opened.is_err() {
                gone();
            }
            opened
        },
    ));
    unsafe {
        engine
            .cast::<ICoreWebView2Environment3>()?
            .CreateCoreWebView2CompositionController(frame, &made)
    }
}

/// None when the browser was left meanwhile.
fn add_page(
    drawn: ICoreWebView2CompositionController,
    base: bool,
    asked: bool,
) -> Com<Option<Page>> {
    let controller: ICoreWebView2Controller = drawn.cast()?;
    let view = unsafe { controller.CoreWebView2()? };
    let Some((id, zoom, stage)) = with(|browser| {
        browser.last_id += 1;
        (!browser.hidden).then(|| (browser.last_id, browser.zoom, browser.stage.clone()))
    })
    .flatten() else {
        unsafe { controller.Close()? };
        return Ok(None);
    };
    let mut agent = PWSTR::null();
    unsafe {
        view.Settings()?
            .cast::<ICoreWebView2Settings2>()?
            .UserAgent(&mut agent)?
    };
    let agent = take_pwstr(agent);
    let spot = stage.spot()?;
    unsafe { drawn.SetRootVisualTarget(&spot)? };
    let page = Page {
        id,
        controller,
        spot,
        view,
        frames: Vec::new(),
        loading: true,
        failed: false,
        tv: false,
        agent,
        base,
        saved: false,
        tab: false,
        asleep: false,
        stirred_at: Instant::now(),
        media: None,
        media_at: Instant::now(),
        began_at: None,
    };
    set_up(&page)?;
    unsafe {
        page.controller
            .cast::<ICoreWebView2Controller2>()?
            .SetDefaultBackgroundColor(BLACK)?;
        page.controller.SetZoomFactor(zoom)?;
        page.controller.SetIsVisible(true)?;
    }
    let below = with(|browser| {
        let below = browser.pages.last().cloned();
        browser.pages.push(page.clone());
        below
    })
    .flatten();
    if let Some(below) = below {
        if asked {
            send(&below, &json!({ "task": "pause" }));
        }
        unsafe { below.controller.SetIsVisible(false)? };
    }
    place();
    come_forward(&page);
    tell_state()?;
    Ok(Some(page))
}

/// Only a page the engine holds for the one in front may fill the screen. The
/// system's focus stays with avalon's window all the same.
fn come_forward(page: &Page) {
    protocol(&page.view, "Page.bringToFront", &json!({}));
}

/// To the page itself it is the one in front, seen or not, or some would stop playing.
fn seem_in_front(view: &ICoreWebView2, so: bool) {
    protocol(
        view,
        "Emulation.setFocusEmulationEnabled",
        &json!({ "enabled": so }),
    );
}

fn set_up(page: &Page) -> Com {
    unsafe {
        let settings: ICoreWebView2Settings4 = page.view.Settings()?.cast()?;
        settings.SetIsStatusBarEnabled(false)?;
        settings.SetAreDevToolsEnabled(cfg!(debug_assertions))?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetAreDefaultScriptDialogsEnabled(false)?;
        settings.SetIsBuiltInErrorPageEnabled(false)?;
        settings.SetIsZoomControlEnabled(false)?;
        settings.SetAreBrowserAcceleratorKeysEnabled(false)?;
        settings.SetIsPasswordAutosaveEnabled(false)?;
        settings.SetIsGeneralAutofillEnabled(false)?;

        page.view.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(PAGE_SCRIPT),
            &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(()))),
        )?;
        seem_in_front(&page.view, true);
        // Pages that can be dark are, like avalon.
        page.view
            .cast::<ICoreWebView2_13>()?
            .Profile()?
            .SetPreferredColorScheme(COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK)?;
        follow(page)?;
        listen(page)?;
        guard(page)
    }
}

/// Where the page is, for the bar.
unsafe fn follow(page: &Page) -> Com {
    let (view, id) = (&page.view, page.id);
    let mut token = 0;
    unsafe {
        view.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut url = PWSTR::null();
                args.Uri(&mut url)?;
                let url = take_pwstr(url);
                // Nothing of this computer opens in a page.
                if !is_web(&url) && !url.starts_with("about:") && !url.starts_with("data:") {
                    return args.SetCancel(true);
                }
                if dress(id, &url)? {
                    // Where the page went by itself, or back: that is on its way
                    // as what it was, and is asked for anew.
                    soon(move || visit_in(id, &url));
                    return Ok(());
                }
                let hidden = is_hidden();
                change(id, |page| {
                    page.loading = true;
                    page.failed = false;
                    page.frames.clear();
                    // What it played is gone. Out of sight it is still there to be closed.
                    page.media = page.media.take().filter(|_| hidden).map(|media| Media {
                        playing: false,
                        ..media
                    });
                });
                Ok(())
            })),
            &mut token,
        )?;
        view.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut well = BOOL::default();
                args.IsSuccess(&mut well)?;
                let mut why = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                args.WebErrorStatus(&mut why)?;
                // Only what was never reached counts: not a page left for another
                // before it was there, nor one that answers with a mistake of its own.
                let unreachable = [
                    COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE,
                    COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
                    COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
                    COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
                    COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
                    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT,
                    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED,
                    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED,
                    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID,
                    COREWEBVIEW2_WEB_ERROR_STATUS_REDIRECT_FAILED,
                ];
                change(id, |page| {
                    page.loading = false;
                    page.failed = !well.as_bool() && unreachable.contains(&why);
                });
                Ok(())
            })),
            &mut token,
        )?;
        // A window a page opened forgets the size it was given once it has a page.
        view.add_ContentLoading(
            &ContentLoadingEventHandler::create(Box::new(move |_, _| {
                let found = with(|browser| {
                    let page = browser.pages.iter().find(|page| page.id == id)?;
                    Some((page.controller.clone(), browser.zoom))
                });
                match found.flatten() {
                    Some((controller, zoom)) => resize(&controller, zoom),
                    None => Ok(()),
                }
            })),
            &mut token,
        )?;
        view.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(|_, _| tell_state())),
            &mut token,
        )?;
        view.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(|_, _| tell_state())),
            &mut token,
        )?;
        view.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(|_, _| tell_state())),
            &mut token,
        )?;
        view.cast::<ICoreWebView2_15>()?.add_FaviconChanged(
            &FaviconChangedEventHandler::create(Box::new(|_, _| tell_state())),
            &mut token,
        )?;
        view.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(|_, _| tell_state())),
            &mut token,
        )
    }
}

/// What page.js has to say, from the page and the ones within it.
unsafe fn listen(page: &Page) -> Com {
    let (view, id) = (&page.view, page.id);
    let mut token = 0;
    unsafe {
        view.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |_, args| heard(id, args))),
            &mut token,
        )?;
        view.cast::<ICoreWebView2_4>()?.add_FrameCreated(
            &FrameCreatedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let frame: ICoreWebView2Frame2 = args.Frame()?.cast()?;
                let mut token = 0;
                frame.add_WebMessageReceived(
                    &FrameWebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                        heard(id, args)
                    })),
                    &mut token,
                )?;
                change_quietly(id, |page| page.frames.push(frame));
                Ok(())
            })),
            &mut token,
        )
    }
}

/// What a page wants of the browser itself: windows, questions, files, the camera.
unsafe fn guard(page: &Page) -> Com {
    let (view, id) = (&page.view, page.id);
    let mut token = 0;
    unsafe {
        view.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |view, args| {
                let (Some(view), Some(args)) = (view, args) else {
                    return Ok(());
                };
                let mut asked_for = BOOL::default();
                args.IsUserInitiated(&mut asked_for)?;
                // A window nobody asked for does not open.
                if !asked_for.as_bool() {
                    return args.SetHandled(true);
                }
                if with(|browser| browser.pages.len() >= MOST_PAGES).unwrap_or(true) {
                    let mut url = PWSTR::null();
                    args.Uri(&mut url)?;
                    args.SetHandled(true)?;
                    return navigate(&view, &take_pwstr(url));
                }
                let deferral = args.GetDeferral()?;
                open_page(Some((args, deferral)), false, |_| Ok(()))
            })),
            &mut token,
        )?;
        view.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                if is_hidden() {
                    soon(move || close_page(id));
                } else {
                    close_page(id);
                }
                Ok(())
            })),
            &mut token,
        )?;
        view.add_ScriptDialogOpening(
            &ScriptDialogOpeningEventHandler::create(Box::new(|_, args| args.map_or(Ok(()), ask))),
            &mut token,
        )?;
        view.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                args.map_or(Ok(()), |args| {
                    args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)
                })
            })),
            &mut token,
        )?;
        view.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else { return Ok(()) };
                args.SetCancel(true)?;
                emit("browser-no-download", ());
                Ok(())
            })),
            &mut token,
        )?;
        view.cast::<ICoreWebView2_18>()?
            .add_LaunchingExternalUriScheme(
                &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                    args.map_or(Ok(()), |args| args.SetCancel(true))
                })),
                &mut token,
            )?;
        view.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                args.ProcessFailedKind(&mut kind)?;
                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                    with(|browser| browser.dead = true);
                    gone();
                } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    && with(|browser| browser.front().is_none_or(|page| page.id != id))
                        .unwrap_or(false)
                {
                    // Nobody sees it, and there is nothing left of it to go back to.
                    soon(move || close_page(id));
                }
                Ok(())
            })),
            &mut token,
        )
    }
}

/// The engine could not start, or has fallen over: avalon's window leaves.
fn gone() {
    if is_hidden() {
        soon(end);
    } else {
        emit("browser-gone", ());
    }
}

fn is_hidden() -> bool {
    with(|browser| browser.hidden).unwrap_or(false)
}

/// Has the page ask for `url` as a television, or as itself again; true if that
/// is a change. The engine only heeds it for what is asked for after.
fn dress(id: u32, url: &str) -> Com<bool> {
    let Some(page) = page_of(id) else {
        return Ok(false);
    };
    let tv = is_for_tv(url, page.tv);
    if tv == page.tv {
        return Ok(false);
    }
    change_quietly(id, |page| page.tv = tv);
    let agent = if tv { TV_AGENT } else { &page.agent };
    unsafe {
        page.view
            .Settings()?
            .cast::<ICoreWebView2Settings2>()?
            .SetUserAgent(&HSTRING::from(agent))?
    };
    Ok(true)
}

/// Signing in from such a page (`was`) goes on as a television too.
fn is_for_tv(url: &str, was: bool) -> bool {
    let under = |page: &str| {
        url.strip_prefix(page)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
    };
    under("https://www.youtube.com/tv") || (was && under("https://accounts.google.com"))
}

/// What comes after the site's name: "www.youtube.com/watch" is youtube.com, and "/watch".
fn parts(url: &str) -> (String, &str) {
    let after = url.split_once("://").map_or(url, |(_, after)| after);
    let end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let host = after[..end].to_ascii_lowercase();
    (
        host.strip_prefix("www.").unwrap_or(&host).to_owned(),
        &after[end..],
    )
}

/// Whether it is on one of these sites, or a part of one ("artist.bandcamp.com").
fn is_of(url: &str, sites: &[String]) -> bool {
    let host = parts(url).0;
    sites.iter().any(|site| {
        host.strip_suffix(site.as_str())
            .is_some_and(|before| before.is_empty() || before.ends_with('.'))
    })
}

/// The page YouTube has for televisions is a site of its own.
fn same_site(one: &str, other: &str) -> bool {
    parts(one).0 == parts(other).0 && is_for_tv(one, false) == is_for_tv(other, false)
}

/// Whether `url` is somewhere within its site, and not where the page is already:
/// a site asked for by its name alone is seen as it was left.
fn leads_on(url: &str, now: &str) -> bool {
    let within = parts(url).1;
    url != now && !within.trim_matches('/').is_empty() && within.trim_end_matches('/') != "/tv"
}

fn address(page: &Page) -> String {
    let mut url = PWSTR::null();
    let _ = unsafe { page.view.Source(&mut url) };
    take_pwstr(url)
}

fn is_web(url: &str) -> bool {
    let start = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    start.starts_with("https://") || start.starts_with("http://")
}

fn change_quietly(id: u32, task: impl FnOnce(&mut Page)) {
    with(|browser| {
        browser
            .pages
            .iter_mut()
            .find(|page| page.id == id)
            .map(task)
    });
}

fn change(id: u32, task: impl FnOnce(&mut Page)) {
    change_quietly(id, task);
    let _ = tell_state();
}

/// Tells avalon's window how the page on top is now.
fn tell_state() -> Com {
    if is_hidden() {
        tell_playing();
    } else if let Some(page) = top_page() {
        emit("browser-page", state_of(&page)?);
    }
    Ok(())
}

fn state_of(page: &Page) -> Com<PageState> {
    let view = &page.view;
    let (mut url, mut title, mut icon) = (PWSTR::null(), PWSTR::null(), PWSTR::null());
    let (mut back, mut forward, mut fullscreen) =
        (BOOL::default(), BOOL::default(), BOOL::default());
    unsafe {
        view.Source(&mut url)?;
        view.DocumentTitle(&mut title)?;
        view.cast::<ICoreWebView2_15>()?.FaviconUri(&mut icon)?;
        view.CanGoBack(&mut back)?;
        view.CanGoForward(&mut forward)?;
        view.ContainsFullScreenElement(&mut fullscreen)?;
    }
    let over_another = with(|browser| browser.pages.len() > 1).unwrap_or(false);
    Ok(PageState {
        url: take_pwstr(url),
        title: take_pwstr(title),
        icon: take_pwstr(icon),
        loading: page.loading,
        failed: page.failed,
        can_go_back: back.as_bool() || (over_another && !page.base),
        can_go_forward: forward.as_bool(),
        fullscreen: fullscreen.as_bool(),
        tv: page.tv,
    })
}

/// A page's word is passed on only if it is of a kind avalon knows, and only from the page on top.
fn heard(id: u32, args: Option<ICoreWebView2WebMessageReceivedEventArgs>) -> Com {
    let Some(args) = args else { return Ok(()) };
    let mut message = PWSTR::null();
    unsafe { args.WebMessageAsJson(&mut message)? };
    match serde_json::from_str::<Told>(&take_pwstr(message)) {
        Ok(Told::Media(media)) => plays(id, media),
        Ok(told) if !is_hidden() && top_page().is_some_and(|page| page.id == id) => {
            emit("browser-told", told);
        }
        _ => {}
    }
    Ok(())
}

/// A page has begun to play, stopped, or gone on to something else.
fn plays(id: u32, media: Media) {
    let told = with(|browser| {
        let page = browser.pages.iter_mut().find(|page| page.id == id)?;
        let began = media.playing && !page.plays();
        page.media = Some(media);
        page.media_at = Instant::now();
        page.stirred_at = page.media_at;
        if began {
            page.began_at = Some(page.media_at);
        }
        // Only one is heard: the last to begin.
        let others = browser
            .pages
            .iter()
            .filter(|page| page.id != id && page.plays());
        let others: Vec<Page> = if began {
            others.cloned().collect()
        } else {
            Vec::new()
        };
        Some((began, others))
    });
    let Some((began, others)) = told.flatten() else {
        return;
    };
    for other in others {
        send(&other, &json!({ "task": "pause" }));
    }
    tell_playing();
    if is_hidden() {
        return rest_later();
    }
    if began && let Some(app) = with(|browser| browser.app.clone()) {
        // avalon's own music makes way, as it does for what plays out of sight.
        let _ = app.emit("browser-began", ());
    }
    if top_page().is_some_and(|page| page.id == id) {
        emit("browser-front", front());
    }
}

/// Tells avalon what plays out of sight and which pages are there, or that there
/// is nothing any longer. While the browser is seen its tabs are not, and they
/// stand as they were left.
fn tell_playing() {
    let (playing, tabs) = (playing(), is_hidden().then(tabs));
    let told = with(|browser| {
        let news = playing.is_some() || browser.told_playing;
        browser.told_playing = playing.is_some();
        browser.told_tabs |= tabs.is_some();
        (browser.app.clone(), news)
    });
    let Some((app, news)) = told else { return };
    if news {
        let _ = app.emit("browser-playing", playing);
    }
    if let Some(tabs) = tabs {
        let _ = app.emit("browser-tabs", tabs);
    }
}

/// The pages out of sight, the last one left first.
pub fn tabs() -> Vec<Tab> {
    let pages = with(|browser| {
        let front = browser.front().map(|page| page.id);
        let mut pages = browser.pages.clone();
        pages.retain(|page| Some(page.id) != front);
        pages
    });
    let pages = pages.into_iter().flatten().rev();
    pages
        .filter_map(|page| {
            Some(Tab {
                media: page.media.is_some(),
                page: tell_of(&page, page.media.clone().unwrap_or_default())?,
            })
        })
        .collect()
}

/// The user is done with one of them.
pub fn close(tab: u32) {
    if with(|browser| browser.front().is_none_or(|page| page.id != tab)).unwrap_or(false) {
        close_page(tab);
    }
}

pub fn playing() -> Option<Playing> {
    played_by(&with(|browser| browser.heard().cloned()).flatten()?)
}

/// What the page in front plays.
pub fn front() -> Option<Playing> {
    played_by(&top_page()?)
}

fn played_by(page: &Page) -> Option<Playing> {
    tell_of(page, page.media.clone()?)
}

fn tell_of(page: &Page, media: Media) -> Option<Playing> {
    let state = state_of(page).ok()?;
    let gone_on = if media.playing {
        page.media_at.elapsed().as_secs_f64()
    } else {
        0.0
    };
    let most = if media.duration > 0.0 {
        media.duration
    } else {
        f64::INFINITY
    };
    Some(Playing {
        id: page.id,
        url: state.url,
        page: state.title,
        icon: state.icon,
        title: media.title,
        artist: media.artist,
        picture: media.picture,
        playing: media.playing,
        position: (media.position + gone_on).min(most),
        duration: media.duration,
        volume: media.volume,
        can_next: media.can_next,
        can_previous: media.can_previous,
    })
}

/// From avalon, to what plays out of sight.
pub fn order(order: Order) {
    let Some(page) = with(|browser| {
        if !matches!(order, Order::Volume(_)) {
            browser.resumes = None;
        }
        browser.heard().cloned()
    })
    .flatten() else {
        return;
    };
    if matches!(order, Order::Close) {
        return close_page(page.id);
    }
    let task = match order {
        Order::Play => json!({ "task": "play" }),
        Order::Pause => json!({ "task": "pause" }),
        Order::Next => json!({ "task": "next" }),
        Order::Previous => json!({ "task": "previous" }),
        Order::Seek(position) => json!({ "task": "seekTo", "position": position }),
        Order::Volume(level) => json!({ "task": "volume", "level": level.clamp(0.0, 1.0) }),
        Order::Close => return,
    };
    wake(page.id);
    send(&page, &task);
    rest_later();
}

pub fn hush(why: Hush, on: bool) {
    let told = with(|browser| {
        let was = !browser.hushed.is_empty();
        browser.hushed.retain(|other| *other != why);
        if on {
            browser.hushed.push(why);
        }
        let is = !browser.hushed.is_empty();
        if !browser.hidden || was == is {
            return None;
        }
        if is {
            let page = browser.heard().filter(|page| page.plays()).cloned()?;
            browser.resumes = Some(page.id);
            return Some((page, "pause"));
        }
        let id = browser.resumes.take()?;
        let page = browser.pages.iter().find(|page| page.id == id).cloned()?;
        Some((page, "play"))
    });
    if let Some((page, task)) = told.flatten() {
        wake(page.id);
        send(&page, &json!({ "task": task }));
    }
}

/// Out of sight and silent, a page is stopped where it is: it runs nothing, and
/// Windows may have its memory. In a while, or it would miss what comes next.
fn rest_later() {
    let Some(app) = with(|browser| browser.app.clone()) else {
        return;
    };
    thread::spawn(move || {
        thread::sleep(SLEEPS_AFTER);
        app.run_on_main_thread(|| rest(SLEEPS_AFTER))
    });
}

/// The pages silent for that long go to sleep. While the browser is seen none
/// does: one may wait for what was opened over it, as for a sign-in.
fn rest(silent_for: Duration) {
    let tired = with(|browser| {
        let hidden = browser.hidden;
        let tired = browser.pages.iter_mut().filter(|page| {
            hidden && !page.asleep && !page.plays() && page.stirred_at.elapsed() >= silent_for
        });
        tired
            .map(|page| {
                page.asleep = true;
                page.clone()
            })
            .collect::<Vec<_>>()
    });
    for page in tired.into_iter().flatten() {
        if put_to_sleep(&page).is_err() {
            change_quietly(page.id, |page| page.asleep = false);
        }
    }
}

fn put_to_sleep(page: &Page) -> Com {
    let id = page.id;
    // The engine does not stop what it holds for seen.
    seem_in_front(&page.view, false);
    unsafe {
        page.view
            .cast::<ICoreWebView2_19>()?
            .SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW)?;
        page.view
            .cast::<ICoreWebView2_3>()?
            .TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
                move |tried, sleeps| {
                    if (tried.is_err() || !sleeps)
                        && let Some(page) = page_of(id)
                    {
                        change_quietly(id, |page| page.asleep = false);
                        seem_in_front(&page.view, true);
                    }
                    Ok(())
                },
            )))
    }
}

fn wake(id: u32) {
    let woken = with(|browser| {
        let zoom = browser.zoom;
        let page = browser.pages.iter_mut().find(|page| page.id == id)?;
        page.stirred_at = Instant::now();
        std::mem::take(&mut page.asleep).then(|| (page.clone(), zoom))
    });
    let Some((page, zoom)) = woken.flatten() else {
        return;
    };
    let up = || unsafe {
        page.view.cast::<ICoreWebView2_3>()?.Resume()?;
        page.view
            .cast::<ICoreWebView2_19>()?
            .SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL)?;
        page.controller.SetZoomFactor(zoom)
    };
    let _: Com = up();
    seem_in_front(&page.view, true);
}

fn ask(args: ICoreWebView2ScriptDialogOpeningEventArgs) -> Com {
    let mut kind = COREWEBVIEW2_SCRIPT_DIALOG_KIND::default();
    let mut message = PWSTR::null();
    unsafe {
        args.Kind(&mut kind)?;
        args.Message(&mut message)?;
        // Nobody is there to answer.
        if is_hidden() {
            return Ok(());
        }
        // Leaving was asked for on the controller: it is not asked again.
        if kind == COREWEBVIEW2_SCRIPT_DIALOG_KIND_BEFOREUNLOAD {
            return args.Accept();
        }
        let deferral = args.GetDeferral()?;
        with(|browser| browser.question = Some(Question { args, deferral }));
    }
    let choice = kind != COREWEBVIEW2_SCRIPT_DIALOG_KIND_ALERT;
    emit(
        "browser-question",
        json!({ "message": take_pwstr(message), "choice": choice }),
    );
    Ok(())
}

pub fn answer(yes: bool) {
    let Some(question) = with(|browser| browser.question.take()).flatten() else {
        return;
    };
    unsafe {
        if yes {
            let _ = question.args.Accept();
        }
        let _ = question.deferral.Complete();
    }
}

pub fn lay_out(top: i32, bottom: i32) {
    with(|browser| (browser.top, browser.bottom) = (top, bottom));
    place();
}

fn place() {
    let Some(page) = top_page() else { return };
    let Some((frame, stage, top, bottom)) = with(|browser| {
        (
            browser.frame,
            browser.stage.clone(),
            browser.top,
            browser.bottom,
        )
    }) else {
        return;
    };
    let mut rect = RECT::default();
    unsafe {
        let _ = GetClientRect(frame, &mut rect);
        rect.bottom = bottom.clamp(1, rect.bottom.max(1));
        rect.top = top.clamp(0, rect.bottom - 1);
        let _ = page.controller.SetBounds(rect);
    }
    let _ = stage.show(&page.spot, rect.top);
}

/// Where the user goes from the page in front. One that plays, or is kept, is not
/// left for another site: that comes on top of it, or back up if it is there already.
pub fn visit(url: &str) {
    let Some(page) = top_page().filter(|_| is_web(url)) else {
        return;
    };
    let pages = with(|browser| browser.pages.clone()).unwrap_or_default();
    if same_site(&address(&page), url) {
        visit_in(page.id, url);
    } else if let Some(other) = there(&pages[..pages.len().saturating_sub(1)], url) {
        // Back from there is here again.
        change_quietly(other.id, |page| page.base = false);
        raise(other.id);
        if leads_on(url, &address(other)) {
            visit_in(other.id, url);
        }
    } else if (page.plays() || page.saved) && pages.len() < MOST_PAGES {
        let to = url.to_owned();
        let _ = open_page(None, false, move |page| {
            visit_in(page.id, &to);
            Ok(())
        });
    } else {
        visit_in(page.id, url);
    }
}

/// Brings a page from under the others to the top.
fn raise(id: u32) {
    let was = with(|browser| {
        let was = browser.pages.last().cloned();
        if let Some(at) = browser.pages.iter().position(|page| page.id == id) {
            let page = browser.pages.remove(at);
            browser.pages.push(page);
        }
        was
    });
    if let Some(was) = was.flatten().filter(|was| was.id != id) {
        let _ = unsafe { was.controller.SetIsVisible(false) };
    }
    show_top();
}

/// The page that is on top now is the one seen.
fn show_top() {
    if let Some(page) = top_page() {
        wake(page.id);
        let _ = unsafe { page.controller.SetIsVisible(true) };
        place();
        come_forward(&page);
        let _ = tell_state();
    }
    tell_playing();
}

fn visit_in(id: u32, url: &str) {
    if let Some(page) = page_of(id) {
        let _ = dress(id, url);
        let _ = navigate(&page.view, url);
    }
}

fn navigate(view: &ICoreWebView2, url: &str) -> Com {
    unsafe { view.Navigate(&HSTRING::from(url)) }
}

pub fn go(to: Go) -> bool {
    let Some(page) = top_page() else { return false };
    let mut can = BOOL::default();
    unsafe {
        match to {
            Go::Reload => page.view.Reload().is_ok(),
            Go::Forward => {
                let _ = page.view.CanGoForward(&mut can);
                can.as_bool() && page.view.GoForward().is_ok()
            }
            Go::Back => {
                let _ = page.view.CanGoBack(&mut can);
                if can.as_bool() {
                    return page.view.GoBack().is_ok();
                }
                let under = with(|browser| browser.pages.iter().rev().nth(1).map(|page| page.id));
                match under.flatten().filter(|_| !page.base) {
                    None => return false,
                    // It stays, under the one it was opened over.
                    Some(_) if page.plays() || page.saved => {
                        with(|browser| browser.pages.rotate_right(1));
                        let _ = page.controller.SetIsVisible(false);
                        show_top();
                    }
                    Some(_) => close_page(page.id),
                }
                true
            }
        }
    }
}

/// A page goes; what was under it is on top again. The last one stays while it is seen.
fn close_page(id: u32) {
    let closed = with(|browser| {
        let at = browser.pages.iter().position(|page| page.id == id)?;
        (browser.pages.len() > 1).then(|| browser.pages.remove(at))
    })
    .flatten();
    let Some(closed) = closed else {
        if is_hidden() && page_of(id).is_some() {
            end();
        }
        return;
    };
    if is_hidden() {
        tell_playing();
    } else {
        show_top();
    }
    unsafe {
        let _ = closed.controller.Close();
    }
}

pub fn mouse(mouse: &Mouse) {
    let Some(page) = top_page() else { return };
    let mut rect = RECT::default();
    // The page counts in its own pixels: the screen's, and then its size.
    let (mut scale, mut zoom) = (1.0, 1.0);
    unsafe {
        let _ = page.controller.Bounds(&mut rect);
        if let Ok(controller) = page.controller.cast::<ICoreWebView2Controller3>() {
            let _ = controller.RasterizationScale(&mut scale);
        }
        let _ = page.controller.ZoomFactor(&mut zoom);
    }
    let kind = match mouse.kind {
        MouseKind::Move => "mouseMoved",
        MouseKind::Press => "mousePressed",
        MouseKind::Release => "mouseReleased",
        MouseKind::Scroll => {
            let at = POINT {
                x: mouse.x as i32 - rect.left,
                y: mouse.y as i32 - rect.top,
            };
            return scroll(&page, at, [mouse.scroll_x, mouse.scroll_y], scale);
        }
    };
    let scale = scale * zoom;
    let pressing = matches!(mouse.kind, MouseKind::Press | MouseKind::Release);
    protocol(
        &page.view,
        "Input.dispatchMouseEvent",
        &json!({
            "type": kind,
            "x": (mouse.x - f64::from(rect.left)) / scale,
            "y": (mouse.y - f64::from(rect.top)) / scale,
            "button": if pressing || mouse.held { "left" } else { "none" },
            "buttons": u8::from(mouse.held),
            "clickCount": mouse.clicks,
            "pointerType": "mouse",
        }),
    );
}

/// The wheel that scrolls the pages.
struct Wheel {
    /// What was scrolled across and down, and was too little to be told yet.
    owed: [f64; 2],
    /// It goes across, not up or down.
    across: bool,
    turned_at: Instant,
}

impl Wheel {
    fn new() -> Self {
        Self {
            owed: [0.0; 2],
            across: false,
            turned_at: Instant::now(),
        }
    }

    /// What it is to be turned by, across and down, for so many points.
    ///
    /// The engine stays with what a movement began on: turned across within it,
    /// a shelf would stand still, as the page is what goes. So the other way is
    /// a movement of its own, and waits for the one before to come to rest.
    fn turn(&mut self, by: [f64; 2]) -> [i32; 2] {
        /// A notch of an ordinary wheel as Windows counts it, and what the usual one scrolls.
        const NOTCH: f64 = 120.0;
        const NOTCH_SCROLLS: f64 = 100.0;
        /// It goes the other way once it goes that much more there.
        const TURNED: f64 = 2.0;
        /// How long a page takes to rest, and a shelf that may still go on to its next picture.
        const PAGE_RESTS: Duration = Duration::from_millis(240);
        const SHELF_RESTS: Duration = Duration::from_millis(520);
        let [across, down] = by.map(f64::abs);
        let (turned, rests) = if self.across {
            (down > TURNED * across, SHELF_RESTS)
        } else {
            (across > TURNED * down, PAGE_RESTS)
        };
        if turned {
            if self.turned_at.elapsed() < rests {
                return [0; 2];
            }
            self.across = !self.across;
            self.owed = [0.0; 2];
        }
        self.turned_at = Instant::now();
        let ways = [SPI_GETWHEELSCROLLCHARS, SPI_GETWHEELSCROLLLINES];
        [0, 1].map(|way| {
            let owed = &mut self.owed[way];
            *owed += by[way] / NOTCH_SCROLLS * NOTCH * USUAL_LINES / notch_lines(ways[way]);
            // Only whole ones can be told; what is left is for the next.
            let turn = owed.round();
            *owed -= turn;
            turn as i32
        })
    }
}

/// Scrolls the page across and down. The engine takes what comes close together
/// for one movement, and evens it out by itself.
fn scroll(page: &Page, mut at: POINT, by: [f64; 2], scale: f64) {
    /// In points: from so far off, it is a new movement to the engine at once.
    const ASIDE: f64 = 16.0;
    let told = with(|browser| {
        let turns = browser.wheel.turn(by.map(|by| by / scale));
        (turns, browser.wheel.across)
    });
    let (Some(([across, down], aside)), Ok(drawn)) = (told, page.controller.cast()) else {
        return;
    };
    let drawn: ICoreWebView2CompositionController = drawn;
    if aside {
        let aside = (ASIDE * scale) as i32;
        at.x += if at.x > aside { -aside } else { aside };
    }
    for (kind, turn) in [
        (COREWEBVIEW2_MOUSE_EVENT_KIND_HORIZONTAL_WHEEL, across),
        // A wheel counts away from the hand.
        (COREWEBVIEW2_MOUSE_EVENT_KIND_WHEEL, -down),
    ] {
        if turn != 0 {
            let keys = COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_NONE;
            let _ = unsafe { drawn.SendMouseInput(kind, keys, turn as u32, at) };
        }
    }
}

/// What a notch of the wheel scrolls by, unless the user has set it otherwise.
const USUAL_LINES: f64 = 3.0;

/// How far a notch goes on this computer, as set for its own mouse: a page
/// heeds that, and avalon's scrolling is not to depend on it.
fn notch_lines(way: SYSTEM_PARAMETERS_INFO_ACTION) -> f64 {
    const MOST: u32 = 100;
    let mut lines = 0u32;
    let asked = unsafe {
        SystemParametersInfoW(
            way,
            0,
            Some((&raw mut lines).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    // None, or whole pages at a time: taken for the usual.
    match lines {
        1..=MOST if asked.is_ok() => f64::from(lines),
        _ => USUAL_LINES,
    }
}

pub fn key(key: &Key) {
    let Some(page) = top_page() else { return };
    let mut event = json!({
        "type": match (&key.text, key.down) {
            (_, false) => "keyUp",
            (Some(_), true) => "keyDown",
            (None, true) => "rawKeyDown",
        },
        "key": key.key,
        "code": key.code,
        "windowsVirtualKeyCode": key.key_code,
        "modifiers": key.modifiers,
    });
    if let Some(text) = key.text.as_ref().filter(|_| key.down) {
        event["text"] = json!(text);
    }
    protocol(&page.view, "Input.dispatchKeyEvent", &event);
}

pub fn tell(task: &Value) {
    if let Some(page) = top_page() {
        send(&page, task);
    }
}

fn send(page: &Page, task: &Value) {
    let task = HSTRING::from(task.to_string());
    unsafe {
        let _ = page.view.PostWebMessageAsJson(&task);
        for frame in &page.frames {
            let _ = frame.PostWebMessageAsJson(&task);
        }
    }
}

pub fn zoom(factor: f64) {
    let factor = factor.clamp(0.25, 5.0);
    let pages = with(|browser| {
        browser.zoom = factor;
        browser.pages.clone()
    });
    // One that sleeps is given it as it wakes.
    for page in pages.into_iter().flatten().filter(|page| !page.asleep) {
        unsafe {
            let _ = page.controller.SetZoomFactor(factor);
        }
    }
}

/// The engine takes a size it believes it has for no change: it is told another first.
fn resize(controller: &ICoreWebView2Controller, zoom: f64) -> Com {
    unsafe {
        controller.SetZoomFactor(zoom + 0.01)?;
        controller.SetZoomFactor(zoom)
    }
}

fn protocol(view: &ICoreWebView2, method: &str, params: &Value) {
    unsafe {
        let _ = view.CallDevToolsProtocolMethod(
            &HSTRING::from(method),
            &HSTRING::from(params.to_string()),
            &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(()))),
        );
    }
}

/// The system's own pointer. A page draws it anew, an arrow or a hand, for
/// whatever avalon's cursor comes over, and avalon's window has no say in it:
/// so it is put away for as long as there are pages. Windows counts these, so
/// each time it is put away it is shown again once.
fn show_pointer(shown: bool) {
    unsafe { ShowCursor(shown) };
}

/// The browser is left. What plays goes on out of sight, though if it is closed
/// only what is of a site for `music`, or was a tab before; the page in front stays
/// too if it is to be kept, and those kept before it do. The others go.
pub fn leave(how: Leave, music: &[String]) {
    answer(false);
    let pages = with(|browser| (!browser.dead).then(|| browser.pages.clone()))
        .flatten()
        .unwrap_or_default();
    let front = pages.last().map(|page| page.id);
    let stays = |page: &Page| {
        let url = address(page);
        let in_front = Some(page.id) == front;
        let kept = if in_front {
            match how {
                Leave::Close => false,
                Leave::Away => page.saved,
                Leave::Keep => !page.failed && is_web(&url),
            }
        } else {
            page.saved
        };
        let plays_on = how != Leave::Close || is_of(&url, music) || (page.tab && !in_front);
        kept || (page.plays() && plays_on)
    };
    let (mut stay, mut go): (Vec<Page>, Vec<Page>) = pages.into_iter().partition(stays);
    for page in &mut stay {
        page.base = true;
        page.tab = true;
        page.saved |= how == Leave::Keep && Some(page.id) == front;
    }
    while stay.iter().filter(|page| page.waits()).count() > MOST_KEPT {
        let oldest = stay.iter().position(Page::waits).unwrap_or_default();
        go.push(stay.remove(oldest));
    }
    if stay.is_empty() {
        return end();
    }
    let Some(frame) = with(|browser| {
        browser.pages = stay.clone();
        browser.hidden = true;
        browser.frame
    }) else {
        return;
    };
    hide_under(frame);
    unsafe {
        // Their picture is not drawn; to a page itself it is still in front, or some would stop.
        for page in &stay {
            let _ = page.controller.SetIsVisible(false);
        }
        for page in go.iter().rev() {
            let _ = page.controller.Close();
        }
    }
    show_pointer(true);
    rest(Duration::ZERO);
    tell_playing();
}

/// Every page goes, and their window with them.
pub fn end() {
    answer(false);
    let Some(browser) = BROWSER.take() else {
        return;
    };
    unsafe {
        if let Some(lookout) = &browser.lookout {
            let _ = lookout.Close();
        }
        for page in browser.pages.iter().rev() {
            let _ = page.controller.Close();
        }
        let _ = DestroyWindow(browser.frame);
    }
    if !browser.hidden {
        show_pointer(true);
    }
    if browser.told_playing {
        let _ = browser.app.emit("browser-playing", None::<Playing>);
    }
    if browser.told_tabs {
        let _ = browser.app.emit("browser-tabs", Vec::<Tab>::new());
    }
}

/// The engine lets go of its files a moment after the last page has closed.
pub fn forget(dir: &Path) -> Result<(), String> {
    const TRIES: u32 = 20;
    const PAUSE: Duration = Duration::from_millis(150);
    let profile = profile(dir);
    for _ in 0..TRIES {
        if !profile.exists() || fs::remove_dir_all(&profile).is_ok() {
            return Ok(());
        }
        thread::sleep(PAUSE);
    }
    Err("The browser's data is still in use. Try again in a moment.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{is_for_tv, is_of, leads_on, same_site};

    #[test]
    fn a_site_is_known_by_its_name_and_its_parts() {
        let music = ["music.youtube.com", "bandcamp.com"].map(str::to_owned);
        assert!(is_of("https://music.youtube.com/watch?v=1", &music));
        assert!(is_of("https://artist.bandcamp.com/album/1", &music));
        assert!(!is_of("https://www.youtube.com/watch?v=1", &music));
        assert!(!is_of("https://notbandcamp.com/", &music));
        assert!(!is_of(
            "https://www.tiktok.com/?u=music.youtube.com",
            &music
        ));
    }

    #[test]
    fn a_site_asked_for_by_its_name_is_seen_as_it_was_left() {
        let song = "https://music.youtube.com/watch?v=1";
        assert!(same_site("https://music.youtube.com/", song));
        assert!(!same_site("https://www.youtube.com/", song));
        assert!(same_site(
            "https://youtube.com",
            "https://www.youtube.com/watch?v=1"
        ));
        assert!(!same_site(
            "https://www.youtube.com/tv",
            "https://www.youtube.com/"
        ));
        assert!(!leads_on("https://music.youtube.com/", song));
        assert!(!leads_on(
            "https://www.youtube.com/tv",
            "https://www.youtube.com/tv#/watch"
        ));
        assert!(leads_on("https://music.youtube.com/library", song));
        assert!(!leads_on(song, song));
    }

    #[test]
    fn only_youtubes_page_for_televisions_and_signing_in_from_it_are_for_one() {
        assert!(is_for_tv("https://www.youtube.com/tv", false));
        assert!(is_for_tv("https://www.youtube.com/tv#/watch?v=1", false));
        assert!(!is_for_tv("https://www.youtube.com/tvshow", true));
        assert!(!is_for_tv("https://www.youtube.com/", true));
        assert!(is_for_tv("https://accounts.google.com/signin", true));
        assert!(!is_for_tv("https://accounts.google.com/signin", false));
    }
}
