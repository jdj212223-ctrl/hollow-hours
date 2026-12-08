//! Shaders (7.1, the launcher's Shaders tab): a look laid over the whole game, the last thing drawn each frame.
//! Built-in ones (CRT, VHS, Noir, Night vision, Pixel, Thermal, Glow) and your own: GLSL fragment shaders dropped in
//! the game's `shaders` folder (.glsl or .frag). Each gets the finished frame as `Texture`, plus `time` (seconds),
//! `res` (the frame's size on screen, in pixels) and `strength` (the launcher's slider, 0..1).
//! A shader that doesn't compile is never used: the launcher shows why, and the game stays as it was.

use super::*;
use std::cell::RefCell;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

/// What every fragment shader starts with (yours too, unless it has its own `#version` line).
pub const PRELUDE: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
uniform float time;
uniform vec2 res;
uniform float strength;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float luma(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }
";

/// The built-in looks: (name, what it does, the shader's body).
pub const BUILTIN: [(&str, &str, &str); 8] = [
    ("Aero", "Glossy and bright: richer colours, a shine across the top, soft glow, bubbles drifting up.", r#"
float bub(vec2 p, vec2 c, float r) {
    float d = length(p - c);
    return smoothstep(r, r - 1.5, d) * smoothstep(r - 4.0, r - 1.0, d);
}
void main() {
    vec3 col = texture2D(Texture, uv).rgb;
    float l = luma(col);
    col = mix(vec3(l), col, 1.0 + 0.45 * strength);
    col = mix(col, col * vec3(0.92, 1.04, 1.12), strength * 0.6);
    vec3 glow = vec3(0.0);
    vec2 px = 2.5 / res;
    for (int i = 0; i < 8; i++) {
        float a = float(i) * 0.785;
        glow += max(texture2D(Texture, uv + vec2(cos(a), sin(a)) * px * 3.0).rgb - 0.55, 0.0);
    }
    col += glow / 8.0 * 1.6 * strength;
    float top = 1.0 - smoothstep(0.0, 0.5, uv.y);
    col += vec3(0.9, 0.97, 1.0) * top * 0.06 * strength;
    vec2 p = uv * res;
    float b = 0.0;
    for (int i = 0; i < 10; i++) {
        float fi = float(i);
        float r = 8.0 + hash(vec2(fi, 3.0)) * 22.0;
        float x = hash(vec2(fi, 1.0)) * res.x + sin(time * 0.6 + fi) * 14.0;
        float y = mod(hash(vec2(fi, 2.0)) * res.y + time * (14.0 + fi * 3.0), res.y + 2.0 * r) - r;
        b += bub(p, vec2(x, y), r);
        b += smoothstep(r * 0.25, 0.0, length(p - vec2(x - r * 0.35, y + r * 0.4))) * 0.8;
    }
    col += vec3(0.85, 0.95, 1.0) * b * 0.35 * strength;
    gl_FragColor = vec4(col, 1.0) * color;
}
"#),
    ("CRT", "A curved tube TV: scanlines, a shadow mask and dark corners.", r#"
void main() {
    vec2 c = uv * 2.0 - 1.0;
    vec2 o = abs(c.yx) / vec2(6.0, 5.0) * strength;
    c = c + c * o * o;
    vec2 u = c * 0.5 + 0.5;
    if (u.x < 0.0 || u.x > 1.0 || u.y < 0.0 || u.y > 1.0) { gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0); return; }
    float ab = 0.0012 * strength;
    vec3 col = vec3(texture2D(Texture, u + vec2(ab, 0.0)).r, texture2D(Texture, u).g, texture2D(Texture, u - vec2(ab, 0.0)).b);
    float s = 0.5 + 0.5 * sin(u.y * res.y * 3.14159);
    col *= mix(1.0, 0.72 + 0.28 * s, strength);
    float m = mod(gl_FragCoord.x, 3.0);
    vec3 mask = vec3(m < 1.0 ? 1.0 : 0.82, (m >= 1.0 && m < 2.0) ? 1.0 : 0.82, m >= 2.0 ? 1.0 : 0.82);
    col *= mix(vec3(1.0), mask, strength * 0.6);
    float v = 16.0 * u.x * u.y * (1.0 - u.x) * (1.0 - u.y);
    col *= mix(1.0, pow(v, 0.3), strength);
    gl_FragColor = vec4(col * (1.0 + 0.15 * strength), 1.0) * color;
}
"#),
    ("VHS", "A worn tape: wobbling lines, colour bleed, a tracking band and noise.", r#"
void main() {
    vec2 u = uv;
    float line = floor(u.y * 240.0);
    float jit = (hash(vec2(line, floor(time * 24.0))) - 0.5) * 0.005 * strength;
    float band = smoothstep(0.0, 0.03, abs(fract(u.y * 0.5 - time * 0.07) - 0.5));
    u.x += jit + (1.0 - band) * 0.012 * strength;
    float ab = 0.004 * strength;
    vec3 col = vec3(texture2D(Texture, u + vec2(ab, 0.0)).r, texture2D(Texture, u).g, texture2D(Texture, u - vec2(ab, 0.0)).b);
    float n = hash(u * res + time * 60.0);
    col += (n - 0.5) * 0.14 * strength;
    col = mix(col, col * vec3(1.06, 0.94, 1.1), strength);
    col *= 1.0 - (1.0 - band) * 0.3 * strength;
    gl_FragColor = vec4(col, 1.0) * color;
}
"#),
    ("Noir", "Black and white, hard contrast, film grain.", r#"
void main() {
    vec3 src = texture2D(Texture, uv).rgb;
    float l = luma(src);
    l = smoothstep(0.05, 0.85, l);
    l += (hash(uv * res + fract(time) * 100.0) - 0.5) * 0.12;
    vec2 c = uv - 0.5;
    l *= 1.0 - dot(c, c) * 1.6;
    gl_FragColor = vec4(mix(src, vec3(l), strength), 1.0) * color;
}
"#),
    ("Night vision", "Green goggles: bright, noisy, seen through a round lens.", r#"
void main() {
    vec3 src = texture2D(Texture, uv).rgb;
    float l = luma(src) * 2.2 + 0.05;
    l += (hash(uv * res + time * 50.0) - 0.5) * 0.25;
    l *= 0.85 + 0.15 * sin(uv.y * res.y * 1.5 + time * 8.0);
    vec2 c = (uv - 0.5) * vec2(res.x / res.y, 1.0);
    float ring = smoothstep(0.62, 0.55, length(c));
    vec3 nv = vec3(0.18, 1.0, 0.3) * l * ring;
    gl_FragColor = vec4(mix(src, nv, strength), 1.0) * color;
}
"#),
    ("Pixel", "Big chunky pixels and fewer colours, like an old console.", r#"
void main() {
    float px = floor(1.0 + 3.0 * strength);
    vec2 q = (floor(uv * res / px) + 0.5) * px / res;
    vec3 col = texture2D(Texture, q).rgb;
    float lv = mix(64.0, 10.0, strength);
    col = floor(col * lv + 0.5) / lv;
    gl_FragColor = vec4(col, 1.0) * color;
}
"#),
    ("Thermal", "A heat camera: cold is blue, warm glows yellow and white.", r#"
vec3 heat(float t) {
    vec3 a = mix(vec3(0.0, 0.0, 0.25), vec3(0.45, 0.0, 0.6), smoothstep(0.0, 0.3, t));
    a = mix(a, vec3(0.95, 0.15, 0.1), smoothstep(0.3, 0.6, t));
    a = mix(a, vec3(1.0, 0.85, 0.1), smoothstep(0.6, 0.85, t));
    return mix(a, vec3(1.0), smoothstep(0.85, 1.0, t));
}
void main() {
    vec3 src = texture2D(Texture, uv).rgb;
    float l = luma(src);
    gl_FragColor = vec4(mix(src, heat(clamp(l * 1.3, 0.0, 1.0)), strength), 1.0) * color;
}
"#),
    ("Glow", "Lights bloom and bleed softly into the dark.", r#"
void main() {
    vec3 col = texture2D(Texture, uv).rgb;
    vec3 sum = vec3(0.0);
    vec2 px = 3.0 / res;
    for (int i = 0; i < 12; i++) {
        float a = float(i) * 0.5236;
        for (int r = 1; r <= 3; r++) {
            vec3 s = texture2D(Texture, uv + vec2(cos(a), sin(a)) * px * float(r) * 2.0).rgb;
            sum += max(s - 0.45, 0.0);
        }
    }
    col += sum / 36.0 * 2.5 * strength;
    gl_FragColor = vec4(col, 1.0) * color;
}
"#),
];

/// The shaders folder (your own .glsl / .frag files).
pub fn dir() -> std::path::PathBuf {
    let d = platform::data_dir().join("shaders");
    if std::fs::create_dir_all(&d).is_ok() {
        let ex = d.join("example-invert.glsl");
        let readme = d.join("README.txt");
        if !readme.exists() {
            let _ = std::fs::write(&readme, "Hollow Hours shaders\n\nPut GLSL fragment shaders here (.glsl or .frag), then pick them in the launcher's Shaders tab.\n\
                Each one gets the finished frame and draws over the whole game. You get:\n  uv        where you are on the frame (0..1)\n  Texture   the frame\n  \
                time      seconds since the game started\n  res       the frame's size on screen, in pixels\n  strength  the launcher's slider (0..1)\n  \
                hash(v), luma(c)  a random number and brightness\n\nWrite just your functions and main(); the lines above are added for you\n\
                (unless your file starts with its own #version line). See example-invert.glsl.\n");
            let _ = std::fs::write(&ex, "// Turns the colours inside out. The slider fades it in.\nvoid main() {\n    vec3 c = texture2D(Texture, uv).rgb;\n    gl_FragColor = vec4(mix(c, 1.0 - c, strength), 1.0) * color;\n}\n");
        }
    }
    d
}

/// Your own shaders (file names), sorted.
pub fn custom() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir()).map(|rd| rd.filter_map(Result::ok).filter_map(|e| {
        let n = e.file_name().to_string_lossy().to_string();
        (n.ends_with(".glsl") || n.ends_with(".frag")).then_some(n)
    }).collect()).unwrap_or_default();
    v.sort();
    v
}

/// The source of a shader by name: a built-in name, or "file:NAME" for one of yours.
fn source(name: &str) -> Result<String, String> {
    if let Some(f) = name.strip_prefix("file:") {
        if f.contains('/') || f.contains('\\') || f.contains("..") { return Err("bad file name".into()); }
        let t = std::fs::read_to_string(dir().join(f)).map_err(|e| format!("can't read {f}: {e}"))?;
        if t.len() > 64 * 1024 { return Err(format!("{f} is too big (64 KB at most)")); }
        return Ok(if t.trim_start().starts_with("#version") { t } else { format!("{PRELUDE}{t}") });
    }
    BUILTIN.iter().find(|(n, _, _)| *n == name).map(|(_, _, body)| format!("{PRELUDE}{body}")).ok_or_else(|| format!("no shader called {name}"))
}

thread_local! {
    /// The look in use: its name and compiled material (None = no shader, or it failed).
    static CUR: RefCell<(String, Option<Material>)> = RefCell::new((String::new(), None));
    /// Why the chosen shader isn't on, if it failed.
    static ERR: RefCell<String> = const { RefCell::new(String::new()) };
}

fn compile(name: &str) -> Result<Material, String> {
    let frag = source(name)?;
    load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: &frag }, MaterialParams {
        uniforms: vec![
            UniformDesc::new("time", UniformType::Float1),
            UniformDesc::new("res", UniformType::Float2),
            UniformDesc::new("strength", UniformType::Float1),
        ],
        ..Default::default()
    }).map_err(|e| {
        let e = format!("{e:?}");
        // The driver's message, trimmed to something that fits on a line.
        e.lines().find(|l| l.contains("ERROR") || l.contains("error")).unwrap_or(&e).chars().take(140).collect()
    })
}

/// Picks a shader ("" = none) and saves the choice. Returns the error if it didn't compile (and then none is used).
pub fn select(name: &str) -> Result<(), String> {
    settings::set(|s| s.shader = name.to_string());
    load(name)
}

/// (Re)compiles a shader without changing the saved choice (the launcher's Reload button, and at start).
pub fn load(name: &str) -> Result<(), String> {
    let res = if name.is_empty() { Ok(None) } else { compile(name).map(Some) };
    let (m, err) = match res { Ok(m) => (m, String::new()), Err(e) => (None, e) };
    CUR.with(|c| *c.borrow_mut() = (name.to_string(), m));
    ERR.with(|e| *e.borrow_mut() = err.clone());
    if err.is_empty() { Ok(()) } else { Err(err) }
}

/// The saved shader, compiled once at start (needs the window, so it's called from the main loop).
pub fn init() {
    let name = settings::with(|s| s.shader.clone());
    if !name.is_empty() { let _ = load(&name); }
}

/// The look in use ("" for none).
pub fn current() -> String { CUR.with(|c| c.borrow().0.clone()) }
/// Why the chosen shader isn't working ("" if it is).
pub fn error() -> String { ERR.with(|e| e.borrow().clone()) }

/// A name for the screen: "CRT", or your file's name without .glsl.
pub fn label(name: &str) -> String {
    if name.is_empty() { return "None".into(); }
    name.strip_prefix("file:").map(|f| f.trim_end_matches(".glsl").trim_end_matches(".frag").to_string()).unwrap_or_else(|| name.to_string())
}

/// Turns the shader on for the next draws (the final frame); call `end` after. False if there's none.
pub fn begin(w: f32, h: f32) -> bool {
    CUR.with(|c| {
        let c = c.borrow();
        let Some(m) = c.1.as_ref() else { return false };
        m.set_uniform("time", get_time() as f32);
        m.set_uniform("res", vec2(w.max(1.0), h.max(1.0)));
        m.set_uniform("strength", settings::with(|s| s.shader_strength).clamp(0.0, 1.0));
        gl_use_material(m);
        true
    })
}

pub fn end() { gl_use_default_material(); }

thread_local! {
    /// Draws a texture with its alpha forced to 1 (see `draw_opaque`).
    static OPAQUE: RefCell<Option<Option<Material>>> = const { RefCell::new(None) };
}

/// 7.2: lays the 3D view down solid. See-through things in 3D (glass, water, bubbles) leave the view's own alpha
/// below 1 where they are, and the dark canvas behind showed through them: grey bubbles in a blue sky.
/// Its colours are already right, so its alpha is simply ignored. Falls back to a normal draw if it can't compile.
pub fn draw_opaque(tex: &Texture2D, x: f32, y: f32, params: DrawTextureParams) {
    let m = OPAQUE.with(|o| o.borrow_mut().get_or_insert_with(|| load_material(
        ShaderSource::Glsl { vertex: VERTEX, fragment: "#version 100\nprecision mediump float;\nvarying vec2 uv;\nvarying vec4 color;\nuniform sampler2D Texture;\nvoid main() { gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0) * color; }\n" },
        MaterialParams::default()).ok()).clone());
    if let Some(m) = &m { gl_use_material(m); }
    draw_texture_ex(tex, x, y, WHITE, params);
    if m.is_some() { gl_use_default_material(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_have_main_and_unique_names() {
        let mut names = std::collections::HashSet::new();
        for (n, d, body) in BUILTIN {
            assert!(names.insert(n), "{n} twice");
            assert!(body.contains("void main()") && body.contains("gl_FragColor"), "{n}");
            assert!(!d.is_empty());
        }
        assert_eq!(label("file:my-look.glsl"), "my-look");
        assert_eq!(label(""), "None");
        assert!(source("file:../settings.json").is_err());
    }
}
