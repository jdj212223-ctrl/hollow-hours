//! VR (6.1): Hollow Hours in a headset, through OpenXR. Meta Quest (the Quest .apk starts straight in VR) and PC
//! headsets (SteamVR, Quest Link / Air Link, Windows Mixed Reality, Monado on Linux: Settings → Web & meta → VR, or
//! start the game with `--vr` / HOLLOW_VR=1).
//!
//! How it works: the game keeps drawing exactly as it does on a screen (the 2D canvas, the 3D view). In the headset:
//!   - Playing in 3D: the world is drawn again for each eye, from where your head really is, at your real height.
//!     Your right hand holds the flashlight (the beam follows it). The HUD (meters, chat, subtitles, prompts) floats in
//!     front of you and follows your gaze lazily.
//!   - Everywhere else (title, menus, the 2D map, the Mac, settings): the game's screen hangs in a dark room in front
//!     of you, like a cinema screen.
//!
//! Controllers count as a gamepad (pad.rs), so every screen works:
//!   left stick = walk (where you look) / move in menus   right stick = snap turn (30°)
//!   A = talk / use / OK   B = back / Esc   X = hide   Y = 2D/3D map   ☰ (left menu) = pause
//!   left grip = sneak   right grip = voice   left stick click = sprint   right stick click = PANIC
//!   right trigger = OK in menus, radio while playing   left trigger = sneak
//! The controllers rumble with the scares (the same moments as the bHaptics vest).
//!
//! The rest of the game is untouched: where there's no headset (or no OpenXR at all, like on a Mac or iPhone), none
//! of this runs.

use super::*;

/// Is the game showing in a headset right now?
pub fn active() -> bool { imp::active() }

/// Is VR started (maybe still waiting for the headset)?
pub fn on() -> bool { imp::on() }

/// Start VR (Quest: at launch; PCs: when asked). Returns why it couldn't, if it couldn't.
pub fn start() -> Result<(), String> { imp::start() }

/// Stop VR (back to the screen only).
pub fn stop() { imp::stop() }

/// Is the 3D world drawn in the headset itself (so the canvas only carries the HUD, on a see-through background)?
pub fn world_mode(g: &Game) -> bool {
    active()
        && g.view3d
        && matches!(g.screen, Screen::Play | Screen::Typing(_) | Screen::Paused)
        && !super::reborn::blacked()
        && !super::tube::blacked()
        && !super::rewrite::crashing()
}

/// Rumble both controllers (amplitude 0..1, seconds).
pub fn buzz(amp: f32, secs: f32) { imp::buzz(amp, secs) }

/// Once a frame, after the canvas is drawn: draw both eyes and hand them to the headset, read the controllers.
pub fn frame(g: &mut Game, canvas: &RenderTarget) { imp::frame(g, canvas) }

/// Should the game try VR on its own at launch? (Quest: yes. PCs: only when asked, since starting VR wakes up SteamVR.)
pub fn wanted_at_launch() -> bool {
    cfg!(target_os = "android") || std::env::var("HOLLOW_VR").is_ok() || std::env::args().any(|a| a == "--vr")
}

/// The eye the 3D view is drawn from right now (VR), instead of the game's own camera.
#[derive(Clone)]
pub struct Eye {
    /// projection × view
    pub m: Mat4,
    /// where the eye is (game units)
    pub pos: Vec3,
    /// where the eye looks
    pub look: Vec3,
    /// where the flashlight points (the right hand)
    pub beam: Vec3,
    pub rt: RenderTarget,
}

thread_local! {
    static EYE: std::cell::RefCell<Option<Eye>> = const { std::cell::RefCell::new(None) };
}

/// The eye being drawn (view3d.rs asks).
pub fn eye() -> Option<Eye> { EYE.with(|e| e.borrow().clone()) }

/// A camera with any matrix (OpenXR's eyes look a little sideways: the two halves of the lens aren't symmetric).
struct EyeCam { m: Mat4, rt: RenderTarget, depth: bool }

impl Camera for EyeCam {
    fn matrix(&self) -> Mat4 { self.m }
    fn depth_enabled(&self) -> bool { self.depth }
    fn render_pass(&self) -> Option<RenderPass> { Some(self.rt.render_pass.clone()) }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> { None }
}

/// The projection for an OpenXR field of view (four angles from the middle; left and down are negative).
pub fn projection(l: f32, r: f32, u: f32, d: f32, near: f32, far: f32) -> Mat4 {
    let (tl, tr, tu, td) = (l.tan(), r.tan(), u.tan(), d.tan());
    let (w, h) = (tr - tl, tu - td);
    Mat4::from_cols(
        vec4(2.0 / w, 0.0, 0.0, 0.0),
        vec4(0.0, 2.0 / h, 0.0, 0.0),
        vec4((tr + tl) / w, (tu + td) / h, -(far + near) / (far - near), -1.0),
        vec4(0.0, 0.0, -2.0 * far * near / (far - near), 0.0),
    )
}

/// OpenXR's room (x right, y up, -z ahead) turned to face `body` (the game's yaw: 0 = east, turning right adds).
pub fn room_to_game(body: f32) -> Mat3 {
    let (s, c) = body.sin_cos();
    Mat3::from_cols(vec3(-s, 0.0, c), vec3(0.0, 1.0, 0.0), vec3(-c, 0.0, -s))
}

/// Game units per real metre: the game's eye height (1.05) is a grown-up's (about 1.6 m).
pub const SCALE: f32 = 1.05 / 1.6;

/// Head yaw and pitch from a direction in the room (yaw: turning right adds, like the game's).
pub fn yaw_pitch(fwd: Vec3) -> (f32, f32) {
    (fwd.x.atan2(-fwd.z), fwd.y.clamp(-1.0, 1.0).asin())
}

/// Lazily follows `target`: stays put until you look more than `slack` away, then glides over.
fn follow(cur: f32, target: f32, slack: f32, dt: f32) -> f32 {
    let mut d = (target - cur) % std::f32::consts::TAU;
    if d > std::f32::consts::PI { d -= std::f32::consts::TAU; }
    if d < -std::f32::consts::PI { d += std::f32::consts::TAU; }
    if d.abs() <= slack { return cur; }
    cur + (d - slack * d.signum()) * (1.0 - (-dt * 4.0).exp())
}

/// A flat picture (the canvas) in 3D: centre, facing yaw, width, height. Its texture is upside down, as render
/// targets are in OpenGL.
fn panel(tex: &Texture2D, centre: Vec3, yaw: f32, w: f32, h: f32, uv: Rect, tint: Color) {
    let right = vec3(-yaw.sin(), 0.0, yaw.cos()) * (w / 2.0);
    let up = vec3(0.0, h / 2.0, 0.0);
    let (u0, u1, v0, v1) = (uv.x, uv.x + uv.w, 1.0 - uv.y, 1.0 - uv.y - uv.h);
    let mesh = Mesh {
        vertices: vec![
            Vertex::new2(centre - right + up, vec2(u0, v0), tint),
            Vertex::new2(centre + right + up, vec2(u1, v0), tint),
            Vertex::new2(centre + right - up, vec2(u1, v1), tint),
            Vertex::new2(centre - right - up, vec2(u0, v1), tint),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Some(tex.clone()),
    };
    draw_mesh(&mesh);
}

/// A controller in your hand (and in the right one, the flashlight).
fn hand(at: Vec3, rot: Mat3, flashlight: bool, lit: bool) {
    let fwd = rot * vec3(0.0, 0.0, -1.0);
    let body = Color::new(0.16, 0.16, 0.19, 1.0);
    for i in 0..5 {
        draw_cube(at + fwd * (i as f32 * 0.025 - 0.03), vec3(0.045, 0.045, 0.045), None, body);
    }
    if flashlight {
        let tip = at + fwd * 0.12;
        draw_cube(at + fwd * 0.07, vec3(0.05, 0.05, 0.05), None, Color::new(0.35, 0.33, 0.3, 1.0));
        draw_sphere(tip, 0.028, None, if lit { Color::new(1.0, 0.92, 0.7, 1.0) } else { Color::new(0.3, 0.3, 0.3, 1.0) });
    } else {
        draw_sphere(at + fwd * 0.08, 0.02, None, Color::new(0.5, 0.45, 0.8, 1.0));
    }
}

/// The dark room the screen hangs in (menus, the title, the 2D map).
fn theater(eye: Vec3, t: f32) {
    clear_background(Color::new(0.008, 0.006, 0.014, 1.0));
    let floor = eye.y - 1.05;
    let c = vec3(eye.x, floor, eye.z);
    for i in -10..=10 {
        let k = i as f32 * 0.6;
        let a = 0.25 - (i as f32).abs() * 0.02;
        let col = Color::new(0.25, 0.18, 0.4, a.max(0.03));
        draw_line_3d(c + vec3(k, 0.0, -6.0), c + vec3(k, 0.0, 6.0), col);
        draw_line_3d(c + vec3(-6.0, 0.0, k), c + vec3(6.0, 0.0, k), col);
    }
    for i in 0..90u32 {
        let h = i.wrapping_mul(2654435761);
        let a = (h % 6283) as f32 / 1000.0;
        let e = -0.2 + ((h / 6283) % 1000) as f32 / 1000.0 * 1.4;
        let p = eye + vec3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * 30.0;
        draw_sphere(p, 0.06, None, Color::new(0.8, 0.75, 1.0, 0.4 + 0.3 * (t * 0.7 + i as f32).sin().abs()));
    }
}

#[cfg(any(target_os = "android", target_os = "windows", target_os = "linux"))]
mod imp {
    use super::*;
    use openxr as xr;
    use std::cell::RefCell;
    use std::collections::HashSet;

    #[cfg(target_os = "android")]
    type G = xr::OpenGlEs;
    #[cfg(not(target_os = "android"))]
    type G = xr::OpenGL;

    const VIEW: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;
    const GL_RGBA8: u32 = 0x8058;
    const GL_SRGB8_ALPHA8: u32 = 0x8C43;
    const GL_READ_FRAMEBUFFER_BINDING: u32 = 0x8CAA;

    struct Hand { grip: xr::Space, aim: xr::Space, path: xr::Path }

    struct Actions {
        set: xr::ActionSet,
        mv: xr::Action<xr::Vector2f>,
        turn: xr::Action<xr::Vector2f>,
        a: xr::Action<bool>,
        b: xr::Action<bool>,
        x: xr::Action<bool>,
        y: xr::Action<bool>,
        menu: xr::Action<bool>,
        panic: xr::Action<bool>,
        sprint: xr::Action<bool>,
        trig_l: xr::Action<f32>,
        trig_r: xr::Action<f32>,
        grip_l: xr::Action<f32>,
        grip_r: xr::Action<f32>,
        buzz: xr::Action<xr::Haptic>,
        hands: [Hand; 2],
    }

    struct Eyes { chain: xr::Swapchain<G>, images: Vec<u32>, rt: RenderTarget, w: u32, h: u32 }

    struct Vr {
        _instance: xr::Instance,
        session: xr::Session<G>,
        waiter: xr::FrameWaiter,
        stream: xr::FrameStream<G>,
        space: xr::Space,
        blend: xr::EnvironmentBlendMode,
        actions: Actions,
        eyes: Vec<Eyes>,
        running: bool,
        fbo: [u32; 2],
        // where you face in the game (snap turns, and the game turning you) and the yaw last given to the game
        body: f32,
        given: Option<f32>,
        panel_yaw: f32,
        turned: bool,
        menu_dir: i32,
        menu_t: f32,
        events: xr::EventDataBuffer,
        last: f64,
    }

    thread_local! {
        static VR: RefCell<Option<Vr>> = const { RefCell::new(None) };
        static TRIED_FAIL: RefCell<Option<String>> = const { RefCell::new(None) };
        // (kept outside VR so the game can ask while a frame is being drawn)
        static RUNNING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static BUZZ: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
    }

    pub fn active() -> bool { RUNNING.with(|r| r.get()) }
    pub fn on() -> bool { ON.with(|r| r.get()) }

    pub fn stop() {
        RUNNING.with(|r| r.set(false));
        ON.with(|r| r.set(false));
        VR.with(|v| {
            if let Some(vr) = v.borrow_mut().take() {
                let _ = vr.session.request_exit();
                let fbo = vr.fbo;
                drop(vr);
                unsafe { miniquad::gl::glDeleteFramebuffers(2, fbo.as_ptr()); }
            }
        });
    }

    pub fn buzz(amp: f32, secs: f32) {
        if !active() { return; }
        BUZZ.with(|b| {
            let (a, s) = b.get().unwrap_or((0.0, 0.0));
            b.set(Some((a.max(amp), s.max(secs))));
        });
    }

    pub fn start() -> Result<(), String> {
        if VR.with(|v| v.borrow().is_some()) { return Ok(()); }
        match unsafe { open() } {
            Ok(vr) => {
                VR.with(|v| *v.borrow_mut() = Some(vr));
                ON.with(|r| r.set(true));
                TRIED_FAIL.with(|t| *t.borrow_mut() = None);
                Ok(())
            }
            Err(e) => {
                eprintln!("VR: {e}");
                TRIED_FAIL.with(|t| *t.borrow_mut() = Some(e.clone()));
                Err(e)
            }
        }
    }

    // ---------------- the graphics context the game already has (OpenXR draws with it) ----------------

    #[cfg(target_os = "linux")]
    unsafe fn binding() -> Result<<G as xr::Graphics>::SessionCreateInfo, String> {
        use std::os::raw::{c_int, c_ulong, c_void};
        type P = *mut c_void;
        let gl = libloading::Library::new("libGL.so.1").map_err(|e| format!("libGL: {e}"))?;
        let cur_dpy: libloading::Symbol<unsafe extern "C" fn() -> P> = gl.get(b"glXGetCurrentDisplay\0").map_err(|e| e.to_string())?;
        let cur_ctx: libloading::Symbol<unsafe extern "C" fn() -> P> = gl.get(b"glXGetCurrentContext\0").map_err(|e| e.to_string())?;
        let cur_draw: libloading::Symbol<unsafe extern "C" fn() -> c_ulong> = gl.get(b"glXGetCurrentDrawable\0").map_err(|e| e.to_string())?;
        let query: libloading::Symbol<unsafe extern "C" fn(P, P, c_int, *mut c_int) -> c_int> = gl.get(b"glXQueryContext\0").map_err(|e| e.to_string())?;
        let choose: libloading::Symbol<unsafe extern "C" fn(P, c_int, *const c_int, *mut c_int) -> *mut P> = gl.get(b"glXChooseFBConfig\0").map_err(|e| e.to_string())?;
        let visual: libloading::Symbol<unsafe extern "C" fn(P, P) -> *mut c_void> = gl.get(b"glXGetVisualFromFBConfig\0").map_err(|e| e.to_string())?;
        let (dpy, ctx, draw) = (cur_dpy(), cur_ctx(), cur_draw());
        if dpy.is_null() || ctx.is_null() { return Err("the game isn't drawing with GLX (VR on Linux needs X11)".into()); }
        let (mut id, mut screen) = (0, 0);
        query(dpy, ctx, 0x8013, &mut id); // GLX_FBCONFIG_ID
        query(dpy, ctx, 0x800C, &mut screen); // GLX_SCREEN
        let attrs = [0x8013, id, 0];
        let mut n = 0;
        let cfgs = choose(dpy, screen, attrs.as_ptr(), &mut n);
        if cfgs.is_null() || n < 1 { return Err("no GLX framebuffer config".into()); }
        let cfg = *cfgs;
        let vi = visual(dpy, cfg);
        // XVisualInfo { Visual *visual; VisualID visualid; ... }
        let visualid = if vi.is_null() { 0 } else { *(vi as *const c_ulong).add(1) as u32 };
        // No waiting for the monitor: the headset sets the pace.
        if let Ok(swap) = gl.get::<unsafe extern "C" fn(P, c_ulong, c_int)>(b"glXSwapIntervalEXT\0") { swap(dpy, draw, 0); }
        std::mem::forget(gl);
        Ok(xr::opengl::SessionCreateInfo::Xlib { x_display: dpy, visualid, glx_fb_config: cfg, glx_drawable: draw, glx_context: ctx })
    }

    #[cfg(target_os = "windows")]
    unsafe fn binding() -> Result<<G as xr::Graphics>::SessionCreateInfo, String> {
        use std::os::raw::{c_char, c_int, c_void};
        type P = *mut c_void;
        let gl = libloading::Library::new("opengl32.dll").map_err(|e| format!("opengl32: {e}"))?;
        let dc: libloading::Symbol<unsafe extern "system" fn() -> P> = gl.get(b"wglGetCurrentDC\0").map_err(|e| e.to_string())?;
        let ctx: libloading::Symbol<unsafe extern "system" fn() -> P> = gl.get(b"wglGetCurrentContext\0").map_err(|e| e.to_string())?;
        let proc_addr: libloading::Symbol<unsafe extern "system" fn(*const c_char) -> P> = gl.get(b"wglGetProcAddress\0").map_err(|e| e.to_string())?;
        let (h_dc, h_glrc) = (dc(), ctx());
        if h_dc.is_null() || h_glrc.is_null() { return Err("no OpenGL context".into()); }
        let swap = proc_addr(b"wglSwapIntervalEXT\0".as_ptr() as _);
        if !swap.is_null() {
            let swap: unsafe extern "system" fn(c_int) -> c_int = std::mem::transmute(swap);
            swap(0);
        }
        std::mem::forget(gl);
        Ok(xr::opengl::SessionCreateInfo::Windows { h_dc: h_dc as _, h_glrc: h_glrc as _ })
    }

    #[cfg(target_os = "android")]
    unsafe fn binding() -> Result<<G as xr::Graphics>::SessionCreateInfo, String> {
        use std::os::raw::{c_int, c_void};
        type P = *mut c_void;
        let egl = libloading::Library::new("libEGL.so").map_err(|e| format!("libEGL: {e}"))?;
        let cur_dpy: libloading::Symbol<unsafe extern "C" fn() -> P> = egl.get(b"eglGetCurrentDisplay\0").map_err(|e| e.to_string())?;
        let cur_ctx: libloading::Symbol<unsafe extern "C" fn() -> P> = egl.get(b"eglGetCurrentContext\0").map_err(|e| e.to_string())?;
        let query: libloading::Symbol<unsafe extern "C" fn(P, P, c_int, *mut c_int) -> u32> = egl.get(b"eglQueryContext\0").map_err(|e| e.to_string())?;
        let choose: libloading::Symbol<unsafe extern "C" fn(P, *const c_int, *mut P, c_int, *mut c_int) -> u32> = egl.get(b"eglChooseConfig\0").map_err(|e| e.to_string())?;
        let interval: libloading::Symbol<unsafe extern "C" fn(P, c_int) -> u32> = egl.get(b"eglSwapInterval\0").map_err(|e| e.to_string())?;
        let (dpy, ctx) = (cur_dpy(), cur_ctx());
        if dpy.is_null() || ctx.is_null() { return Err("no EGL context".into()); }
        let mut id = 0;
        query(dpy, ctx, 0x3028, &mut id); // EGL_CONFIG_ID
        let attrs = [0x3028, id, 0x3038]; // EGL_CONFIG_ID, id, EGL_NONE
        let (mut cfg, mut n): (P, c_int) = (std::ptr::null_mut(), 0);
        choose(dpy, attrs.as_ptr(), &mut cfg, 1, &mut n);
        if n < 1 { return Err("no EGL config".into()); }
        interval(dpy, 0);
        std::mem::forget(egl);
        Ok(xr::opengles::SessionCreateInfo::Android { display: dpy as _, config: cfg as _, context: ctx as _ })
    }

    #[cfg(target_os = "android")]
    unsafe fn platform() -> xr::AndroidPlatformInfo {
        // The JavaVM, from the thread's JNIEnv (JNINativeInterface entry 219 is GetJavaVM).
        let env = miniquad::native::android::attach_jni_env() as *mut *const *const std::os::raw::c_void;
        let get_vm: unsafe extern "C" fn(*mut *const *const std::os::raw::c_void, *mut *mut std::os::raw::c_void) -> i32 =
            std::mem::transmute(*(*env).add(219));
        let mut vm = std::ptr::null_mut();
        get_vm(env, &mut vm);
        xr::AndroidPlatformInfo::new(vm, miniquad::native::android::ACTIVITY as _)
    }

    unsafe fn open() -> Result<Vr, String> {
        #[cfg(target_os = "android")]
        let pi = platform();
        #[cfg(not(target_os = "android"))]
        let pi = ();
        let entry = xr::Entry::load(&pi).map_err(|e| format!("no OpenXR here ({e})"))?;
        let have = entry.enumerate_extensions().map_err(|e| format!("OpenXR extensions: {e}"))?;
        let mut ext = xr::ExtensionSet::default();
        #[cfg(target_os = "android")]
        {
            if !have.khr_opengl_es_enable { return Err("this headset can't draw with OpenGL ES".into()); }
            ext.khr_opengl_es_enable = true;
            ext.khr_android_create_instance = true;
        }
        #[cfg(not(target_os = "android"))]
        {
            if !have.khr_opengl_enable { return Err("this VR runtime can't draw with OpenGL".into()); }
            ext.khr_opengl_enable = true;
        }
        let instance = entry
            .create_instance(
                &xr::ApplicationInfo { application_name: "Hollow Hours", application_version: 61, engine_name: "Hollow Hours", engine_version: 61, api_version: xr::Version::new(1, 0, 0) },
                &ext, &[], &pi,
            )
            .map_err(|e| format!("couldn't start OpenXR: {e}"))?;
        let system = instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY).map_err(|e| format!("no headset found ({e})"))?;
        let _ = instance.graphics_requirements::<G>(system).map_err(|e| format!("graphics requirements: {e}"))?;
        let blend = instance.enumerate_environment_blend_modes(system, VIEW).ok().and_then(|b| b.first().copied()).unwrap_or(xr::EnvironmentBlendMode::OPAQUE);
        let info = binding()?;
        let (session, waiter, stream) = instance.create_session::<G>(system, &info).map_err(|e| format!("couldn't open the headset ({e})"))?;
        let actions = make_actions(&instance, &session)?;
        let space = session.create_reference_space(xr::ReferenceSpaceType::LOCAL, xr::Posef::IDENTITY).map_err(|e| e.to_string())?;

        // One swapchain per eye, a little under the recommended size on a Quest (it draws every cube twice).
        let formats = session.enumerate_swapchain_formats().map_err(|e| e.to_string())?;
        let format = [GL_RGBA8, GL_SRGB8_ALPHA8].into_iter().find(|f| formats.contains(f)).or(formats.first().copied()).ok_or("no swapchain formats")?;
        let k = if cfg!(target_os = "android") { 0.8 } else { 1.0 };
        let mut eyes = vec![];
        for v in instance.enumerate_view_configuration_views(system, VIEW).map_err(|e| e.to_string())? {
            let (w, h) = (((v.recommended_image_rect_width as f32 * k) as u32).max(64), ((v.recommended_image_rect_height as f32 * k) as u32).max(64));
            let chain = session
                .create_swapchain(&xr::SwapchainCreateInfo {
                    create_flags: xr::SwapchainCreateFlags::EMPTY,
                    usage_flags: xr::SwapchainUsageFlags::COLOR_ATTACHMENT | xr::SwapchainUsageFlags::TRANSFER_DST,
                    format, sample_count: 1, width: w, height: h, face_count: 1, array_size: 1, mip_count: 1,
                })
                .map_err(|e| format!("swapchain: {e}"))?;
            let images = chain.enumerate_images().map_err(|e| e.to_string())?;
            let rt = render_target_ex(w, h, RenderTargetParams { sample_count: 1, depth: true });
            eyes.push(Eyes { chain, images, rt, w, h });
        }
        let mut fbo = [0u32; 2];
        miniquad::gl::glGenFramebuffers(2, fbo.as_mut_ptr());
        if let Ok(p) = instance.properties() { eprintln!("VR: {} {}", p.runtime_name, p.runtime_version); }
        Ok(Vr {
            _instance: instance, session, waiter, stream, space, blend, actions, eyes, running: false, fbo,
            body: 0.0, given: None, panel_yaw: 0.0, turned: false, menu_dir: 0, menu_t: 0.0,
            events: xr::EventDataBuffer::new(), last: get_time(),
        })
    }

    fn make_actions(instance: &xr::Instance, session: &xr::Session<G>) -> Result<Actions, String> {
        let e = |e: xr::sys::Result| e.to_string();
        let set = instance.create_action_set("play", "Play", 0).map_err(e)?;
        let lr = [instance.string_to_path("/user/hand/left").map_err(e)?, instance.string_to_path("/user/hand/right").map_err(e)?];
        let mv = set.create_action::<xr::Vector2f>("move", "Walk", &[]).map_err(e)?;
        let turn = set.create_action::<xr::Vector2f>("turn", "Turn", &[]).map_err(e)?;
        let a = set.create_action::<bool>("a", "Talk / use / OK", &[]).map_err(e)?;
        let b = set.create_action::<bool>("b", "Back", &[]).map_err(e)?;
        let x = set.create_action::<bool>("x", "Hide", &[]).map_err(e)?;
        let y = set.create_action::<bool>("y", "2D / 3D map", &[]).map_err(e)?;
        let menu = set.create_action::<bool>("menu", "Pause", &[]).map_err(e)?;
        let panic = set.create_action::<bool>("panic", "PANIC", &[]).map_err(e)?;
        let sprint = set.create_action::<bool>("sprint", "Sprint", &[]).map_err(e)?;
        let trig_l = set.create_action::<f32>("trigger_left", "Sneak", &[]).map_err(e)?;
        let trig_r = set.create_action::<f32>("trigger_right", "OK / radio", &[]).map_err(e)?;
        let grip_l = set.create_action::<f32>("grip_left", "Sneak (grip)", &[]).map_err(e)?;
        let grip_r = set.create_action::<f32>("grip_right", "Voice", &[]).map_err(e)?;
        let grip = set.create_action::<xr::Posef>("grip", "Hand", &lr).map_err(e)?;
        let aim = set.create_action::<xr::Posef>("aim", "Pointing", &lr).map_err(e)?;
        let buzz = set.create_action::<xr::Haptic>("buzz", "Rumble", &lr).map_err(e)?;

        let p = |s: &str| instance.string_to_path(s).unwrap_or(xr::Path::NULL);
        // Quest (Touch), Valve Index, HTC Vive, and the simplest controllers of all (every runtime has those).
        let touch = vec![
            xr::Binding::new(&mv, p("/user/hand/left/input/thumbstick")),
            xr::Binding::new(&turn, p("/user/hand/right/input/thumbstick")),
            xr::Binding::new(&a, p("/user/hand/right/input/a/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/b/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/x/click")),
            xr::Binding::new(&y, p("/user/hand/left/input/y/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/menu/click")),
            xr::Binding::new(&panic, p("/user/hand/right/input/thumbstick/click")),
            xr::Binding::new(&sprint, p("/user/hand/left/input/thumbstick/click")),
            xr::Binding::new(&trig_l, p("/user/hand/left/input/trigger/value")),
            xr::Binding::new(&trig_r, p("/user/hand/right/input/trigger/value")),
            xr::Binding::new(&grip_l, p("/user/hand/left/input/squeeze/value")),
            xr::Binding::new(&grip_r, p("/user/hand/right/input/squeeze/value")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        let index = vec![
            xr::Binding::new(&mv, p("/user/hand/left/input/thumbstick")),
            xr::Binding::new(&turn, p("/user/hand/right/input/thumbstick")),
            xr::Binding::new(&a, p("/user/hand/right/input/a/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/b/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/a/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/b/click")),
            xr::Binding::new(&y, p("/user/hand/right/input/thumbstick/click")),
            xr::Binding::new(&sprint, p("/user/hand/left/input/thumbstick/click")),
            xr::Binding::new(&trig_l, p("/user/hand/left/input/trigger/value")),
            xr::Binding::new(&trig_r, p("/user/hand/right/input/trigger/value")),
            xr::Binding::new(&grip_l, p("/user/hand/left/input/squeeze/value")),
            xr::Binding::new(&grip_r, p("/user/hand/right/input/squeeze/value")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        let vive = vec![
            xr::Binding::new(&mv, p("/user/hand/left/input/trackpad")),
            xr::Binding::new(&turn, p("/user/hand/right/input/trackpad")),
            xr::Binding::new(&a, p("/user/hand/right/input/trackpad/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/menu/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/menu/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/trackpad/click")),
            xr::Binding::new(&trig_l, p("/user/hand/left/input/trigger/value")),
            xr::Binding::new(&trig_r, p("/user/hand/right/input/trigger/value")),
            xr::Binding::new(&y, p("/user/hand/left/input/squeeze/click")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        let simple = vec![
            xr::Binding::new(&a, p("/user/hand/right/input/select/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/select/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/menu/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/menu/click")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        for (profile, b) in [
            ("/interaction_profiles/oculus/touch_controller", touch),
            ("/interaction_profiles/valve/index_controller", index),
            ("/interaction_profiles/htc/vive_controller", vive),
            ("/interaction_profiles/khr/simple_controller", simple),
        ] {
            if let Err(err) = instance.suggest_interaction_profile_bindings(p(profile), &b) { eprintln!("VR: {profile}: {err}"); }
        }
        session.attach_action_sets(&[&set]).map_err(e)?;
        let hand = |i: usize| -> Result<Hand, String> {
            Ok(Hand {
                grip: grip.create_space(session, lr[i], xr::Posef::IDENTITY).map_err(e)?,
                aim: aim.create_space(session, lr[i], xr::Posef::IDENTITY).map_err(e)?,
                path: lr[i],
            })
        };
        let hands = [hand(0)?, hand(1)?];
        Ok(Actions { set, mv, turn, a, b, x, y, menu, panic, sprint, trig_l, trig_r, grip_l, grip_r, buzz, hands })
    }

    fn v3(v: xr::Vector3f) -> Vec3 { vec3(v.x, v.y, v.z) }
    fn rot(q: xr::Quaternionf) -> Mat3 { Mat3::from_quat(Quat::from_xyzw(q.x, q.y, q.z, q.w).normalize()) }

    pub fn frame(g: &mut Game, canvas: &RenderTarget) {
        let gone = VR.with(|v| {
            let mut v = v.borrow_mut();
            let Some(vr) = v.as_mut() else { return false };
            match unsafe { vr.frame(g, canvas) } {
                Ok(keep) => !keep,
                Err(e) => { eprintln!("VR: {e}"); g.log.push(format!("VR stopped: {e}")); true }
            }
        });
        if gone {
            stop();
            g.status = "VR is off (the headset went away).".into();
        }
        set_default_camera();
    }

    impl Vr {
        /// Returns false once the headset is done with us.
        unsafe fn frame(&mut self, g: &mut Game, canvas: &RenderTarget) -> Result<bool, String> {
            let now = get_time();
            let dt = ((now - self.last) as f32).clamp(0.0, 0.1);
            self.last = now;
            while let Some(ev) = self._instance.poll_event(&mut self.events).map_err(|e| e.to_string())? {
                match ev {
                    xr::Event::SessionStateChanged(s) => match { eprintln!("VR: {:?}", s.state()); s.state() } {
                        xr::SessionState::READY => { self.session.begin(VIEW).map_err(|e| e.to_string())?; self.running = true; RUNNING.with(|r| r.set(true)); }
                        xr::SessionState::STOPPING => { self.session.end().map_err(|e| e.to_string())?; self.running = false; RUNNING.with(|r| r.set(false)); }
                        xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => { self.running = false; RUNNING.with(|r| r.set(false)); return Ok(false); }
                        _ => {}
                    },
                    xr::Event::InstanceLossPending(_) => return Ok(false),
                    _ => {}
                }
            }
            if !self.running { return Ok(true); }
            let fs = self.waiter.wait().map_err(|e| e.to_string())?;
            self.stream.begin().map_err(|e| e.to_string())?;
            if !fs.should_render {
                self.stream.end(fs.predicted_display_time, self.blend, &[]).map_err(|e| e.to_string())?;
                return Ok(true);
            }
            let time = fs.predicted_display_time;
            let ac = &self.actions;
            self.session.sync_actions(&[(&ac.set).into()]).map_err(|e| e.to_string())?;
            let world = world_mode(g);

            // ---- the controllers: a gamepad for the game ----
            let s = &self.session;
            let on = |a: &xr::Action<bool>| a.state(s, xr::Path::NULL).map(|x| x.current_state).unwrap_or(false);
            let val = |a: &xr::Action<f32>| a.state(s, xr::Path::NULL).map(|x| x.current_state).unwrap_or(0.0);
            let stick = |a: &xr::Action<xr::Vector2f>| a.state(s, xr::Path::NULL).map(|x| vec2(x.current_state.x, x.current_state.y)).unwrap_or(Vec2::ZERO);
            let dead = |v: Vec2| if v.length() < 0.2 { Vec2::ZERO } else { v * ((v.length() - 0.2) / 0.8 / v.length()) };
            let (mv, turn) = (dead(stick(&ac.mv)), dead(stick(&ac.turn)));
            let mut b: HashSet<pad::Vb> = HashSet::new();
            let mut add = |c: bool, v: pad::Vb| if c { b.insert(v); };
            add(on(&ac.a), pad::Vb::South);
            add(on(&ac.b), pad::Vb::East);
            add(on(&ac.x), pad::Vb::West);
            add(on(&ac.y), pad::Vb::North);
            add(on(&ac.menu), pad::Vb::Start);
            add(on(&ac.panic), pad::Vb::Select);
            add(on(&ac.sprint), pad::Vb::LeftThumb);
            add(val(&ac.trig_l) > 0.5, pad::Vb::LeftTrigger2);
            add(val(&ac.grip_l) > 0.5, pad::Vb::LeftTrigger);
            add(val(&ac.grip_r) > 0.5, pad::Vb::RightTrigger);
            add(val(&ac.trig_r) > 0.5, if world { pad::Vb::RightTrigger2 } else { pad::Vb::South });
            let mut left = Vec2::ZERO;
            if world {
                left = mv;
                // Snap turns: 30° a flick, so nobody gets sick.
                if turn.x.abs() > 0.7 && !self.turned { self.body += 30f32.to_radians() * turn.x.signum(); self.turned = true; }
                if turn.x.abs() < 0.3 { self.turned = false; }
            } else {
                // In menus a stick is the arrow keys (held: it repeats).
                let s = if mv != Vec2::ZERO { mv } else { turn };
                let dir = if s.y > 0.6 { 1 } else if s.y < -0.6 { 2 } else if s.x < -0.6 { 3 } else if s.x > 0.6 { 4 } else { 0 };
                if dir != self.menu_dir { self.menu_dir = dir; self.menu_t = 0.0; } else { self.menu_t += dt; }
                let fire = dir != 0 && (self.menu_t == 0.0 || self.menu_t > 0.4 && ((self.menu_t * 8.0) as i32 % 2 == 0));
                let held = [pad::Vb::DPadUp, pad::Vb::DPadDown, pad::Vb::DPadLeft, pad::Vb::DPadRight];
                if fire { b.insert(held[dir as usize - 1]); }
                // The 2D map still walks with the stick.
                if g.screen == Screen::Play { left = mv; }
            }
            pad::feed_vr(b, left, Vec2::ZERO);

            // Rumble.
            if let Some((amp, secs)) = BUZZ.with(|b| b.take()) {
                for h in &ac.hands {
                    let v = xr::HapticVibration::new().amplitude(amp.clamp(0.0, 1.0)).duration(xr::Duration::from_nanos((secs * 1e9) as i64)).frequency(xr::FREQUENCY_UNSPECIFIED);
                    let _ = ac.buzz.apply_feedback(&self.session, h.path, &v);
                }
            }

            // ---- where your head and hands are ----
            let (_, views) = self.session.locate_views(VIEW, time, &self.space).map_err(|e| e.to_string())?;
            if views.len() < self.eyes.len() { return Err("the headset lost its eyes".into()); }
            let head_pos = views.iter().map(|v| v3(v.pose.position)).sum::<Vec3>() / views.len() as f32;
            let head_rot = rot(views[0].pose.orientation);
            let (hy, hp) = yaw_pitch(head_rot * vec3(0.0, 0.0, -1.0));
            // The game turned you (a cutscene, a spot, the bridge): your body turns with it.
            if let Some(given) = self.given { if (g.yaw - given).abs() > 1e-4 { self.body += g.yaw - given; } }
            if world || g.screen == Screen::Play {
                g.yaw = self.body + hy;
                g.pitch = hp.clamp(-1.1, 1.1);
                self.given = Some(g.yaw);
            } else {
                self.given = None;
            }
            let m = room_to_game(self.body);
            // Leaning is real; walking around the room isn't (it would take you through walls): 0.4 m at most.
            let off = head_pos;
            let clamp = vec3(off.x.clamp(-0.4, 0.4), off.y.clamp(-0.6, 0.4), off.z.clamp(-0.4, 0.4)) - off;
            let anchor = view3d::eye_anchor(g);
            let to_game = |p: Vec3| anchor + m * ((p + clamp) * SCALE);
            let mut hands = vec![];
            for (i, h) in ac.hands.iter().enumerate() {
                let l = h.grip.locate(&self.space, time).map_err(|e| e.to_string())?;
                let a = h.aim.locate(&self.space, time).map_err(|e| e.to_string())?;
                if l.location_flags.contains(xr::SpaceLocationFlags::POSITION_VALID) {
                    let aim = if a.location_flags.contains(xr::SpaceLocationFlags::ORIENTATION_VALID) { m * rot(a.pose.orientation) } else { m * rot(l.pose.orientation) };
                    hands.push((i, to_game(v3(l.pose.position)), m * rot(l.pose.orientation), aim));
                }
            }
            let beam = hands.iter().find(|h| h.0 == 1).map(|h| h.3 * vec3(0.0, 0.0, -1.0));
            let game_yaw = self.body + hy;
            let slack = if world { 0.5 } else { 0.6 };
            self.panel_yaw = follow(self.panel_yaw, game_yaw, slack, dt);
            let t = get_time() as f32;

            // ---- both eyes ----
            let mut layer_views = vec![];
            for (i, view) in views.iter().enumerate().take(self.eyes.len()) {
                let eye = &mut self.eyes[i];
                let pos = to_game(v3(view.pose.position));
                let r = m * rot(view.pose.orientation);
                let fov = view.fov;
                let proj = projection(fov.angle_left, fov.angle_right, fov.angle_up, fov.angle_down, 0.03, 120.0);
                let mat = proj * Mat4::from_mat3(r.transpose()) * Mat4::from_translation(-pos);
                let look = r * vec3(0.0, 0.0, -1.0);
                let cam = EyeCam { m: mat, rt: eye.rt.clone(), depth: true };
                if world {
                    EYE.with(|e| *e.borrow_mut() = Some(Eye { m: mat, pos, look, beam: beam.unwrap_or(look), rt: eye.rt.clone() }));
                    view3d::render(g, &eye.rt);
                    EYE.with(|e| *e.borrow_mut() = None);
                    set_camera(&cam);
                    for h in &hands { hand(h.1, h.3, h.0 == 1, true); }
                    // The HUD floats in front of you, always on top.
                    set_camera(&EyeCam { m: mat, rt: eye.rt.clone(), depth: false });
                    let d = 1.1;
                    let c = anchor + vec3(self.panel_yaw.cos(), 0.0, self.panel_yaw.sin()) * d + vec3(0.0, -0.05, 0.0);
                    let w = 1.45;
                    panel(&canvas.texture, c, self.panel_yaw, w, w * VH / vw(), Rect::new(0.0, 0.0, 1.0, 1.0), WHITE);
                } else {
                    set_camera(&cam);
                    theater(pos, t);
                    let d = 2.2;
                    let c = anchor + vec3(self.panel_yaw.cos(), 0.0, self.panel_yaw.sin()) * d;
                    let w = 2.7;
                    // a soft glow behind the screen
                    panel(&canvas.texture, c + vec3(self.panel_yaw.cos(), 0.0, self.panel_yaw.sin()) * 0.05, self.panel_yaw, w * 1.04, w * VH / vw() * 1.06, Rect::new(0.0, 0.0, 0.01, 0.01), Color::new(0.4, 0.3, 0.7, 0.35));
                    // (an opaque back, so the screen never looks washed out)
                    panel(&canvas.texture, c + vec3(self.panel_yaw.cos(), 0.0, self.panel_yaw.sin()) * 0.01, self.panel_yaw, w, w * VH / vw(), Rect::new(0.0, 0.0, 0.0, 0.0), BLACK);
                    panel(&canvas.texture, c, self.panel_yaw, w, w * VH / vw(), Rect::new(0.0, 0.0, 1.0, 1.0), WHITE);
                    for h in &hands { hand(h.1, h.3, false, false); }
                }
                get_internal_gl().flush();
                // Hand the picture over.
                let idx = eye.chain.acquire_image().map_err(|e| e.to_string())?;
                eye.chain.wait_image(xr::Duration::INFINITE).map_err(|e| e.to_string())?;
                let src = match get_internal_gl().quad_context.texture_raw_id(eye.rt.texture.raw_miniquad_id()) {
                    miniquad::RawId::OpenGl(id) => id,
                    #[allow(unreachable_patterns)]
                    _ => 0,
                };
                blit(self.fbo, src, eye.images[idx as usize], eye.w as i32, eye.h as i32);
                eye.chain.release_image().map_err(|e| e.to_string())?;
            }
            for (view, eye) in views.iter().zip(self.eyes.iter()) {
                layer_views.push(
                    xr::CompositionLayerProjectionView::new().pose(view.pose).fov(view.fov).sub_image(
                        xr::SwapchainSubImage::new().swapchain(&eye.chain).image_array_index(0).image_rect(xr::Rect2Di {
                            offset: xr::Offset2Di { x: 0, y: 0 },
                            extent: xr::Extent2Di { width: eye.w as i32, height: eye.h as i32 },
                        }),
                    ),
                );
            }
            let layer = xr::CompositionLayerProjection::new().space(&self.space).views(&layer_views);
            self.stream.end(time, self.blend, &[&layer]).map_err(|e| e.to_string())?;
            Ok(true)
        }
    }

    /// Copies an eye's picture into the headset's image.
    unsafe fn blit(fbo: [u32; 2], src: u32, dst: u32, w: i32, h: i32) {
        use miniquad::gl::*;
        let (mut read, mut draw) = (0, 0);
        glGetIntegerv(GL_READ_FRAMEBUFFER_BINDING, &mut read);
        glGetIntegerv(GL_DRAW_FRAMEBUFFER_BINDING, &mut draw);
        glBindFramebuffer(GL_READ_FRAMEBUFFER, fbo[0]);
        glFramebufferTexture2D(GL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, src, 0);
        glBindFramebuffer(GL_DRAW_FRAMEBUFFER, fbo[1]);
        glFramebufferTexture2D(GL_DRAW_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, dst, 0);
        glDisable(GL_SCISSOR_TEST);
        glBlitFramebuffer(0, 0, w, h, 0, 0, w, h, GL_COLOR_BUFFER_BIT, GL_LINEAR);
        glFramebufferTexture2D(GL_DRAW_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, 0, 0);
        glBindFramebuffer(GL_READ_FRAMEBUFFER, read as u32);
        glBindFramebuffer(GL_DRAW_FRAMEBUFFER, draw as u32);
    }
}

#[cfg(not(any(target_os = "android", target_os = "windows", target_os = "linux")))]
mod imp {
    use super::*;
    pub fn active() -> bool { false }
    pub fn on() -> bool { false }
    pub fn start() -> Result<(), String> { Err("VR needs OpenXR, which this system doesn't have (try Windows, Linux or a Meta Quest)".into()) }
    pub fn stop() {}
    pub fn buzz(_: f32, _: f32) {}
    pub fn frame(_: &mut Game, _: &RenderTarget) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_turns_the_way_the_game_does() {
        // Facing east (yaw 0): ahead in the room (-z) is east (+x), the right hand (+x) is south (+z).
        let m = room_to_game(0.0);
        assert!((m * vec3(0.0, 0.0, -1.0) - vec3(1.0, 0.0, 0.0)).length() < 1e-5);
        assert!((m * vec3(1.0, 0.0, 0.0) - vec3(0.0, 0.0, 1.0)).length() < 1e-5);
        // Turning your head right adds to the game's yaw, like the mouse does.
        let (yaw, pitch) = yaw_pitch(vec3(0.5f32.sin(), 0.0, -0.5f32.cos()));
        assert!((yaw - 0.5).abs() < 1e-5 && pitch.abs() < 1e-5);
        // And where the head looks in the game is the body's yaw plus the head's.
        let body = 1.0;
        let f = room_to_game(body) * vec3(0.5f32.sin(), 0.0, -0.5f32.cos());
        assert!((f - vec3((body + 0.5).cos(), 0.0, (body + 0.5).sin())).length() < 1e-5);
    }

    #[test]
    fn a_symmetric_fov_is_an_ordinary_projection() {
        let p = projection(-0.7, 0.7, 0.7, -0.7, 0.1, 100.0);
        let q = Mat4::perspective_rh_gl(1.4, 1.0, 0.1, 100.0);
        for (a, b) in p.to_cols_array().iter().zip(q.to_cols_array()) { assert!((a - b).abs() < 1e-4); }
    }

    #[test]
    fn the_screen_waits_then_follows() {
        assert_eq!(follow(0.0, 0.3, 0.5, 0.016), 0.0);
        let f = follow(0.0, 1.5, 0.5, 0.1);
        assert!(f > 0.0 && f < 1.0);
    }
}
