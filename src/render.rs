//! Materials: lit + fogged geometry (opaque / alpha) and soft additive billboards.
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation, PipelineParams};
use macroquad::prelude::*;

const VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying vec4 color;
varying vec3 wpos;
varying vec3 nrm;
varying float emis;
varying vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
uniform float Time;
void main() {
    vec4 w = Model * vec4(position, 1.0);
    // texcoord.y = how much this vertex sways in the marsh breeze
    float s = texcoord.y;
    w.x += sin(Time * 1.1 + w.x * 0.31 + w.z * 0.17) * s;
    w.z += cos(Time * 0.9 + w.x * 0.23 - w.z * 0.29) * s * 0.7;
    wpos = w.xyz;
    gl_Position = Projection * w;
    color = color0 / 255.0;
    nrm = normal.xyz;
    emis = normal.w;
    uv = texcoord;
}"#;

const FRAG: &str = r#"#version 100
precision highp float;
varying vec4 color;
varying vec3 wpos;
varying vec3 nrm;
varying float emis;
varying vec2 uv;
uniform vec3 CamPos;
uniform vec4 FogColor;
uniform vec3 SunDir;
uniform vec3 SunCol;
uniform vec3 SkyAmb;
uniform vec3 GndAmb;
uniform float Time;
uniform vec4 L0Pos;
uniform vec3 L0Col;
uniform vec4 L1Pos;
uniform vec3 L1Col;
vec3 plight(vec3 n, vec4 lp, vec3 lc) {
    vec3 d = lp.xyz - wpos;
    float a = max(1.0 - length(d) / max(lp.w, 0.001), 0.0);
    return lc * a * a * (0.45 + 0.55 * max(dot(n, normalize(d)), 0.0));
}
void main() {
    vec3 n = length(nrm) > 0.001 ? normalize(nrm) : vec3(0.0, 1.0, 0.0);
    vec3 light = mix(GndAmb, SkyAmb, n.y * 0.5 + 0.5) + SunCol * max(dot(n, SunDir), 0.0);
    light += plight(n, L0Pos, L0Col) + plight(n, L1Pos, L1Col);
    vec3 c = color.rgb * light;
    float alpha = color.a;
    if (uv.x > 0.5) {
        // water: slow interference ripples + a fresnel-ish lift toward the horizon
        float r = sin(wpos.x * 0.55 + Time * 0.8) * sin(wpos.z * 0.47 - Time * 0.6)
                + 0.5 * sin(wpos.x * 1.7 - wpos.z * 1.3 + Time * 1.7);
        vec3 v = normalize(CamPos - wpos);
        float fres = pow(1.0 - max(v.y, 0.0), 3.0);
        c += vec3(0.02, 0.07, 0.08) * r * 0.5;
        c = mix(c, FogColor.rgb * 1.15 + vec3(0.03, 0.08, 0.09) * r, fres * 0.75);
        alpha = mix(alpha, 0.96, fres);
    }
    c = mix(c, color.rgb * 1.55, emis);
    float dist = length(wpos - CamPos);
    float low = 1.0 + clamp((4.0 - wpos.y) * 0.1, 0.0, 0.6);
    float f = 1.0 - exp(-dist * FogColor.a * low);
    f *= 1.0 - emis * 0.5;
    c = mix(c, FogColor.rgb, f);
    gl_FragColor = vec4(c, alpha);
}"#;

const PVERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec4 color;
varying vec3 wpos;
varying vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    vec4 w = Model * vec4(position, 1.0);
    wpos = w.xyz;
    gl_Position = Projection * w;
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const PFRAG: &str = r#"#version 100
precision highp float;
varying vec4 color;
varying vec3 wpos;
varying vec2 uv;
uniform vec3 CamPos;
uniform vec4 FogColor;
void main() {
    float d = length(uv - vec2(0.5)) * 2.0;
    float a = pow(max(1.0 - d, 0.0), 1.7) * color.a;
    a *= exp(-length(wpos - CamPos) * FogColor.a * 0.45);
    if (a < 0.004) discard;
    gl_FragColor = vec4(color.rgb, a);
}"#;

pub struct Env {
    pub cam_pos: Vec3,
    pub fog: Color,
    pub fog_density: f32,
    pub sun_dir: Vec3,
    pub sun: Vec3,
    pub sky_amb: Vec3,
    pub gnd_amb: Vec3,
    pub time: f32,
    pub l0: (Vec3, f32, Vec3),
    pub l1: (Vec3, f32, Vec3),
}

pub struct Gfx {
    pub opaque: Material,
    pub alpha: Material,
    pub add: Material,
}

fn lit_uniforms() -> Vec<UniformDesc> {
    vec![
        UniformDesc::new("CamPos", UniformType::Float3),
        UniformDesc::new("FogColor", UniformType::Float4),
        UniformDesc::new("SunDir", UniformType::Float3),
        UniformDesc::new("SunCol", UniformType::Float3),
        UniformDesc::new("SkyAmb", UniformType::Float3),
        UniformDesc::new("GndAmb", UniformType::Float3),
        UniformDesc::new("Time", UniformType::Float1),
        UniformDesc::new("L0Pos", UniformType::Float4),
        UniformDesc::new("L0Col", UniformType::Float3),
        UniformDesc::new("L1Pos", UniformType::Float4),
        UniformDesc::new("L1Col", UniformType::Float3),
    ]
}

impl Gfx {
    pub fn new() -> Gfx {
        let blend = |dst| {
            Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), dst))
        };
        let opaque = load_material(
            ShaderSource::Glsl { vertex: VERT, fragment: FRAG },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    cull_face: CullFace::Nothing,
                    ..Default::default()
                },
                uniforms: lit_uniforms(),
                ..Default::default()
            },
        )
        .expect("opaque material");
        let alpha = load_material(
            ShaderSource::Glsl { vertex: VERT, fragment: FRAG },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true, // miniquad turns the depth test off entirely without this
                    cull_face: CullFace::Nothing,
                    color_blend: blend(BlendFactor::OneMinusValue(BlendValue::SourceAlpha)),
                    ..Default::default()
                },
                uniforms: lit_uniforms(),
                ..Default::default()
            },
        )
        .expect("alpha material");
        let add = load_material(
            ShaderSource::Glsl { vertex: PVERT, fragment: PFRAG },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true, // miniquad turns the depth test off entirely without this
                    cull_face: CullFace::Nothing,
                    color_blend: blend(BlendFactor::One),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("CamPos", UniformType::Float3),
                    UniformDesc::new("FogColor", UniformType::Float4),
                ],
                ..Default::default()
            },
        )
        .expect("additive material");
        Gfx { opaque, alpha, add }
    }

    pub fn apply(&self, e: &Env) {
        let fog = vec4(e.fog.r, e.fog.g, e.fog.b, e.fog_density);
        for m in [&self.opaque, &self.alpha] {
            m.set_uniform("CamPos", e.cam_pos);
            m.set_uniform("FogColor", fog);
            m.set_uniform("SunDir", e.sun_dir.normalize());
            m.set_uniform("SunCol", e.sun);
            m.set_uniform("SkyAmb", e.sky_amb);
            m.set_uniform("GndAmb", e.gnd_amb);
            m.set_uniform("Time", e.time);
            m.set_uniform("L0Pos", e.l0.0.extend(e.l0.1));
            m.set_uniform("L0Col", e.l0.2);
            m.set_uniform("L1Pos", e.l1.0.extend(e.l1.1));
            m.set_uniform("L1Col", e.l1.2);
        }
        self.add.set_uniform("CamPos", e.cam_pos);
        self.add.set_uniform("FogColor", fog);
    }
}

/// World position -> screen pixels. None when behind the camera.
pub fn project(m: &Mat4, p: Vec3) -> Option<Vec2> {
    let c = *m * p.extend(1.0);
    if c.w <= 0.05 {
        return None;
    }
    Some(vec2((c.x / c.w * 0.5 + 0.5) * screen_width(), (0.5 - c.y / c.w * 0.5) * screen_height()))
}
