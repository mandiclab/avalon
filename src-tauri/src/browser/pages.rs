//! The pages of the browser on Windows: a black window under avalon's, and in it
//! the web engine (WebView2). Links that open a window of their own come on top
//! of the page they were on, and go when they are left.
//!
//! The pages never have the focus of the system: what is pressed and typed
//! reaches them through the engine's own protocol for it (DevTools' `Input`),
//! where it counts as the real thing, and they are told they are in front.
//!
//! All of it lives on the main thread, as the engine asks. Nothing is borrowed
//! while the engine is called: it may call back at once.

use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::{
        Foundation::{HWND, RECT},
        UI::WindowsAndMessaging::{DestroyWindow, GetClientRect, ShowCursor},
    },
    core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR},
};

use super::{Go, Key, LABEL, Mouse, MouseKind, PageState, ublock::Ublock};
use crate::{
    commands::{CommandError, CommandResult},
    layers::{Under, make_under},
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
const BLACK: COREWEBVIEW2_COLOR = COREWEBVIEW2_COLOR {
    A: 255,
    R: 0,
    G: 0,
    B: 0,
};

struct Browser {
    app: AppHandle,
    frame: HWND,
    engine: Option<ICoreWebView2Environment>,
    /// The last one is on top.
    pages: Vec<Page>,
    /// Sees uBlock Origin come up, before the first page is asked for. Never shown.
    lookout: Option<ICoreWebView2Controller>,
    /// The strip of the window the pages have.
    top: i32,
    bottom: i32,
    zoom: f64,
    question: Option<Question>,
    last_id: u32,
}

#[derive(Clone)]
struct Page {
    id: u32,
    controller: ICoreWebView2Controller,
    view: ICoreWebView2,
    /// The pages within the page (a player, a sign-in).
    frames: Vec<ICoreWebView2Frame2>,
    loading: bool,
    failed: bool,
    /// It is there as a television.
    tv: bool,
    /// What it says it is anywhere else.
    agent: String,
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

/// Puts the window of the pages right behind avalon's and opens `url` in it.
pub fn begin(
    app: &AppHandle,
    dir: &Path,
    shield: Option<PathBuf>,
    url: &str,
    top: i32,
) -> CommandResult<()> {
    if !is_web(url) {
        return Err(CommandError::from("This is not a web page".to_owned()));
    }
    end();
    start(app, dir, shield, url, top).map_err(|e| CommandError::from(e.message()))
}

fn start(app: &AppHandle, dir: &Path, shield: Option<PathBuf>, url: &str, top: i32) -> Com {
    let Under { window, height } = make_under(app, LABEL)?;
    BROWSER.set(Some(Browser {
        app: app.clone(),
        frame: window,
        engine: None,
        pages: Vec::new(),
        lookout: None,
        top,
        bottom: height,
        zoom: 1.0,
        question: None,
        last_id: 0,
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
                    open_page(None, move |page| first_page(page, shield, url))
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
/// is what it asked with: the new page is then that window.
fn open_page(
    asked: Option<(
        ICoreWebView2NewWindowRequestedEventArgs,
        ICoreWebView2Deferral,
    )>,
    ready: impl FnOnce(&Page) -> Com + 'static,
) -> Com {
    let Some((Some(engine), frame)) = with(|browser| (browser.engine.clone(), browser.frame))
    else {
        return Ok(());
    };
    let made =
        CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |made, controller| {
            let opened = made.and_then(|()| {
                let controller = controller.ok_or_else(windows::core::Error::empty)?;
                let Some(page) = add_page(controller)? else {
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
        }));
    unsafe { engine.CreateCoreWebView2Controller(frame, &made) }
}

/// None when the browser was left meanwhile.
fn add_page(controller: ICoreWebView2Controller) -> Com<Option<Page>> {
    let view = unsafe { controller.CoreWebView2()? };
    let Some((id, zoom)) = with(|browser| {
        browser.last_id += 1;
        (browser.last_id, browser.zoom)
    }) else {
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
    let page = Page {
        id,
        controller,
        view,
        frames: Vec::new(),
        loading: true,
        failed: false,
        tv: false,
        agent,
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
        send(&below, &json!({ "task": "pause" }));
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
        protocol(
            &page.view,
            "Emulation.setFocusEmulationEnabled",
            &json!({ "enabled": true }),
        );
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
                change(id, |page| {
                    page.loading = true;
                    page.failed = false;
                    page.frames.clear();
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
                open_page(Some((args, deferral)), |_| Ok(()))
            })),
            &mut token,
        )?;
        view.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                close_page(id);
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
            &ProcessFailedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                args.ProcessFailedKind(&mut kind)?;
                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                    gone();
                }
                Ok(())
            })),
            &mut token,
        )
    }
}

/// The engine could not start, or has fallen over: avalon's window leaves.
fn gone() {
    emit("browser-gone", ());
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
    if let Some(page) = top_page() {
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
        can_go_back: back.as_bool() || over_another,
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
    if top_page().is_some_and(|page| page.id == id)
        && let Ok(told) = serde_json::from_str::<Told>(&take_pwstr(message))
    {
        emit("browser-told", told);
    }
    Ok(())
}

fn ask(args: ICoreWebView2ScriptDialogOpeningEventArgs) -> Com {
    let mut kind = COREWEBVIEW2_SCRIPT_DIALOG_KIND::default();
    let mut message = PWSTR::null();
    unsafe {
        args.Kind(&mut kind)?;
        args.Message(&mut message)?;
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
    let Some((frame, top, bottom)) = with(|browser| (browser.frame, browser.top, browser.bottom))
    else {
        return;
    };
    let mut rect = RECT::default();
    unsafe {
        let _ = GetClientRect(frame, &mut rect);
        rect.bottom = bottom.clamp(1, rect.bottom.max(1));
        rect.top = top.clamp(0, rect.bottom - 1);
        let _ = page.controller.SetBounds(rect);
    }
}

pub fn visit(url: &str) {
    if let Some(page) = top_page()
        && is_web(url)
    {
        visit_in(page.id, url);
    }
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
                let over_another = with(|browser| browser.pages.len() > 1).unwrap_or(false);
                if over_another {
                    close_page(page.id);
                }
                over_another
            }
        }
    }
}

/// A window opened by a page goes; what was under it is on top again. The last one stays.
fn close_page(id: u32) {
    let closed = with(|browser| {
        let at = browser.pages.iter().position(|page| page.id == id)?;
        (browser.pages.len() > 1).then(|| browser.pages.remove(at))
    })
    .flatten();
    let Some(closed) = closed else { return };
    if let Some(page) = top_page() {
        unsafe {
            let _ = page.controller.SetIsVisible(true);
        }
        place();
        come_forward(&page);
        let _ = tell_state();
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
    let scale = scale * zoom;
    let kind = match mouse.kind {
        MouseKind::Move => "mouseMoved",
        MouseKind::Press => "mousePressed",
        MouseKind::Release => "mouseReleased",
        MouseKind::Scroll => "mouseWheel",
    };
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
            "deltaX": mouse.scroll_x / scale,
            "deltaY": mouse.scroll_y / scale,
            "pointerType": "mouse",
        }),
    );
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
    for page in pages.into_iter().flatten() {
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
    show_pointer(true);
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
    use super::is_for_tv;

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
