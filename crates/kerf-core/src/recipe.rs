use crate::csg::{csg_difference, csg_intersection, csg_union};
use crate::error::{KerfError, Result};
use crate::math::{Mat4, Vec2, Vec3};
use crate::mesh::{Mesh, PartMotion, Scene, ScenePart};
use crate::primitives;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::f64::consts::{PI, TAU};

fn default_units() -> String {
    "mm".to_string()
}

fn default_step() -> f64 {
    1.0
}

fn default_color() -> String {
    "#E07A5F".to_string()
}

fn default_material() -> String {
    "pla".to_string()
}

/// Numeric parameter value: either a literal float or an arithmetic expression referencing recipe params.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExprVal {
    Number(f64),
    Expr(String),
}

impl ExprVal {
    pub fn eval(&self, vars: &HashMap<String, f64>) -> Result<f64> {
        match self {
            ExprVal::Number(v) => Ok(*v),
            ExprVal::Expr(s) => eval_expr(s, vars),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamDef {
    pub default: f64,
    pub min: f64,
    pub max: f64,
    #[serde(default = "default_step")]
    pub step: f64,
    #[serde(default = "default_units")]
    pub unit: String,
    #[serde(default)]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MotionDef {
    Hinge {
        pivot: [ExprVal; 3],
        axis: [ExprVal; 3],
        min_deg: ExprVal,
        max_deg: ExprVal,
    },
    Spin {
        pivot: [ExprVal; 3],
        axis: [ExprVal; 3],
        gear_ratio: ExprVal,
    },
    Slide {
        axis: [ExprVal; 3],
        travel_mm: ExprVal,
    },
}

impl MotionDef {
    pub fn resolve(&self, vars: &HashMap<String, f64>) -> Result<PartMotion> {
        match self {
            MotionDef::Hinge {
                pivot,
                axis,
                min_deg,
                max_deg,
            } => Ok(PartMotion::Hinge {
                pivot: [
                    pivot[0].eval(vars)?,
                    pivot[1].eval(vars)?,
                    pivot[2].eval(vars)?,
                ],
                axis: [
                    axis[0].eval(vars)?,
                    axis[1].eval(vars)?,
                    axis[2].eval(vars)?,
                ],
                min_deg: min_deg.eval(vars)?,
                max_deg: max_deg.eval(vars)?,
            }),
            MotionDef::Spin {
                pivot,
                axis,
                gear_ratio,
            } => Ok(PartMotion::Spin {
                pivot: [
                    pivot[0].eval(vars)?,
                    pivot[1].eval(vars)?,
                    pivot[2].eval(vars)?,
                ],
                axis: [
                    axis[0].eval(vars)?,
                    axis[1].eval(vars)?,
                    axis[2].eval(vars)?,
                ],
                gear_ratio: gear_ratio.eval(vars)?,
            }),
            MotionDef::Slide { axis, travel_mm } => Ok(PartMotion::Slide {
                axis: [
                    axis[0].eval(vars)?,
                    axis[1].eval(vars)?,
                    axis[2].eval(vars)?,
                ],
                travel_mm: travel_mm.eval(vars)?,
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ShapeNode {
    // Primitives
    Box {
        size: [ExprVal; 3],
    },
    RoundedBox {
        size: [ExprVal; 3],
        radius: ExprVal,
        #[serde(default)]
        segments: Option<usize>,
    },
    HollowBox {
        size: [ExprVal; 3],
        wall: ExprVal,
        #[serde(default)]
        floor: Option<ExprVal>,
    },
    Cylinder {
        radius: ExprVal,
        height: ExprVal,
        #[serde(default)]
        segments: Option<usize>,
    },
    Cone {
        radius_bottom: ExprVal,
        radius_top: ExprVal,
        height: ExprVal,
        #[serde(default)]
        segments: Option<usize>,
    },
    Tube {
        outer_radius: ExprVal,
        inner_radius: ExprVal,
        height: ExprVal,
        #[serde(default)]
        segments: Option<usize>,
    },
    Sphere {
        radius: ExprVal,
        #[serde(default)]
        u_segments: Option<usize>,
        #[serde(default)]
        v_segments: Option<usize>,
    },
    Torus {
        major_radius: ExprVal,
        minor_radius: ExprVal,
        #[serde(default)]
        major_segments: Option<usize>,
        #[serde(default)]
        minor_segments: Option<usize>,
    },
    Prism {
        sides: ExprVal,
        radius: ExprVal,
        height: ExprVal,
    },
    ExtrudePolygon {
        outer: Vec<[ExprVal; 2]>,
        #[serde(default)]
        holes: Vec<Vec<[ExprVal; 2]>>,
        height: ExprVal,
    },
    SpurGear {
        teeth: ExprVal,
        module: ExprVal,
        height: ExprVal,
        #[serde(default)]
        pressure_angle_deg: Option<ExprVal>,
        #[serde(default)]
        bore_radius: Option<ExprVal>,
        #[serde(default)]
        clearance: Option<ExprVal>,
        #[serde(default)]
        internal: Option<bool>,
        #[serde(default)]
        outer_ring_radius: Option<ExprVal>,
        #[serde(default)]
        phase_deg: Option<ExprVal>,
    },
    LBracket {
        arm_length: ExprVal,
        arm_height: ExprVal,
        width: ExprVal,
        thickness: ExprVal,
        rib_thickness: ExprVal,
    },
    Rib {
        length: ExprVal,
        height: ExprVal,
        thickness: ExprVal,
    },
    ClampProfile {
        desk_thickness: ExprVal,
        width: ExprVal,
        wall: ExprVal,
        hook_drop: ExprVal,
        hook_depth: ExprVal,
    },
    PhoneStandProfile {
        phone_width: ExprVal,
        tilt_deg: ExprVal,
        slot_depth: ExprVal,
        cable_notch: ExprVal,
        wall: ExprVal,
    },
    CableCombProfile {
        slots: ExprVal,
        cable_dia: ExprVal,
        desk_thickness: ExprVal,
        wall: ExprVal,
    },

    // Transforms
    Translate {
        offset: [ExprVal; 3],
        child: Box<ShapeNode>,
    },
    RotateDeg {
        angles: [ExprVal; 3],
        child: Box<ShapeNode>,
    },
    Scale {
        factors: [ExprVal; 3],
        child: Box<ShapeNode>,
    },
    Mirror {
        normal: [ExprVal; 3],
        child: Box<ShapeNode>,
    },

    // CSG Booleans
    Union {
        children: Vec<ShapeNode>,
    },
    Difference {
        children: Vec<ShapeNode>,
    },
    Intersection {
        children: Vec<ShapeNode>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartDef {
    pub id: String,
    pub name: String,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default = "default_material")]
    pub material: String,
    #[serde(default)]
    pub motion: Option<MotionDef>,
    #[serde(alias = "ops")]
    pub shape: ShapeNode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub name: String,
    pub title: String,
    pub description: String,
    #[serde(default = "default_units")]
    pub units: String,
    #[serde(default)]
    pub author_note: String,
    #[serde(default)]
    pub params: BTreeMap<String, ParamDef>,
    pub parts: Vec<PartDef>,
}

impl Recipe {
    pub fn from_toml(toml_str: &str) -> Result<Self> {
        toml::from_str(toml_str).map_err(|e| KerfError::RecipeParse(e.to_string()))
    }

    pub fn from_json(json_str: &str) -> Result<Self> {
        serde_json::from_str(json_str).map_err(|e| KerfError::RecipeParse(e.to_string()))
    }

    pub fn to_toml_string(&self) -> Result<String> {
        toml::to_string_pretty(self).map_err(|e| KerfError::RecipeParse(e.to_string()))
    }

    /// Resolves parameter map applying user overrides (clamped to `[min, max]`).
    pub fn resolve_params(&self, overrides: &HashMap<String, f64>) -> Result<HashMap<String, f64>> {
        let mut resolved = HashMap::with_capacity(self.params.len() + overrides.len());
        for (k, def) in &self.params {
            let val = match overrides.get(k) {
                Some(&v) => {
                    if !v.is_finite() {
                        return Err(KerfError::InvalidParam {
                            name: k.clone(),
                            reason: "value must be finite".into(),
                        });
                    }
                    v.clamp(def.min, def.max)
                }
                None => def.default,
            };
            resolved.insert(k.clone(), val);
        }
        // Allow extra overrides for ad-hoc recipes that reference undeclared vars
        for (k, &v) in overrides {
            if !resolved.contains_key(k) {
                if !v.is_finite() {
                    return Err(KerfError::InvalidParam {
                        name: k.clone(),
                        reason: "value must be finite".into(),
                    });
                }
                resolved.insert(k.clone(), v);
            }
        }
        Ok(resolved)
    }

    /// Evaluates the recipe into a concrete multi-part `Scene`.
    pub fn evaluate(&self, overrides: &HashMap<String, f64>) -> Result<(Scene, HashMap<String, f64>)> {
        let vars = self.resolve_params(overrides)?;
        let mut parts = Vec::with_capacity(self.parts.len());

        for pdef in &self.parts {
            let mut mesh = eval_shape(&pdef.shape, &vars)?;
            mesh.ensure_outward_normals();
            let motion = match &pdef.motion {
                Some(m) => Some(m.resolve(&vars)?),
                None => None,
            };
            parts.push(ScenePart {
                id: pdef.id.clone(),
                name: pdef.name.clone(),
                color: pdef.color.clone(),
                material: pdef.material.clone(),
                motion,
                mesh,
            });
        }

        let scene = Scene {
            name: self.name.clone(),
            title: self.title.clone(),
            description: self.description.clone(),
            units: self.units.clone(),
            parts,
        };
        Ok((scene, vars))
    }
}

pub fn eval_shape(node: &ShapeNode, vars: &HashMap<String, f64>) -> Result<Mesh> {
    match node {
        ShapeNode::Box { size } => {
            let sx = size[0].eval(vars)?;
            let sy = size[1].eval(vars)?;
            let sz = size[2].eval(vars)?;
            Ok(primitives::box_mesh(sx, sy, sz))
        }
        ShapeNode::RoundedBox {
            size,
            radius,
            segments,
        } => {
            let sx = size[0].eval(vars)?;
            let sy = size[1].eval(vars)?;
            let sz = size[2].eval(vars)?;
            let r = radius.eval(vars)?;
            Ok(primitives::rounded_box(sx, sy, sz, r, segments.unwrap_or(5)))
        }
        ShapeNode::HollowBox { size, wall, floor } => {
            let sx = size[0].eval(vars)?;
            let sy = size[1].eval(vars)?;
            let sz = size[2].eval(vars)?;
            let w = wall.eval(vars)?;
            let f = match floor {
                Some(fl) => fl.eval(vars)?,
                None => w,
            };
            Ok(primitives::hollow_box(sx, sy, sz, w, f))
        }
        ShapeNode::Cylinder {
            radius,
            height,
            segments,
        } => Ok(primitives::cylinder(
            radius.eval(vars)?,
            height.eval(vars)?,
            segments.unwrap_or(32),
        )),
        ShapeNode::Cone {
            radius_bottom,
            radius_top,
            height,
            segments,
        } => Ok(primitives::cone(
            radius_bottom.eval(vars)?,
            radius_top.eval(vars)?,
            height.eval(vars)?,
            segments.unwrap_or(32),
        )),
        ShapeNode::Tube {
            outer_radius,
            inner_radius,
            height,
            segments,
        } => Ok(primitives::tube(
            outer_radius.eval(vars)?,
            inner_radius.eval(vars)?,
            height.eval(vars)?,
            segments.unwrap_or(32),
        )),
        ShapeNode::Sphere {
            radius,
            u_segments,
            v_segments,
        } => Ok(primitives::sphere(
            radius.eval(vars)?,
            u_segments.unwrap_or(28),
            v_segments.unwrap_or(18),
        )),
        ShapeNode::Torus {
            major_radius,
            minor_radius,
            major_segments,
            minor_segments,
        } => Ok(primitives::torus(
            major_radius.eval(vars)?,
            minor_radius.eval(vars)?,
            major_segments.unwrap_or(32),
            minor_segments.unwrap_or(18),
        )),
        ShapeNode::Prism {
            sides,
            radius,
            height,
        } => Ok(primitives::prism(
            sides.eval(vars)?.round().max(3.0) as usize,
            radius.eval(vars)?,
            height.eval(vars)?,
        )),
        ShapeNode::ExtrudePolygon {
            outer,
            holes,
            height,
        } => {
            let mut outer_pts = Vec::with_capacity(outer.len());
            for pt in outer {
                outer_pts.push(Vec2::new(pt[0].eval(vars)?, pt[1].eval(vars)?));
            }
            let mut hole_pts = Vec::with_capacity(holes.len());
            for h in holes {
                let mut ring = Vec::with_capacity(h.len());
                for pt in h {
                    ring.push(Vec2::new(pt[0].eval(vars)?, pt[1].eval(vars)?));
                }
                hole_pts.push(ring);
            }
            primitives::extrude_polygon(&outer_pts, &hole_pts, height.eval(vars)?)
        }
        ShapeNode::SpurGear {
            teeth,
            module,
            height,
            pressure_angle_deg,
            bore_radius,
            clearance,
            internal,
            outer_ring_radius,
            phase_deg,
        } => {
            let z = teeth.eval(vars)?.round().max(5.0) as usize;
            let m = module.eval(vars)?;
            let h = height.eval(vars)?;
            let pa = match pressure_angle_deg {
                Some(e) => e.eval(vars)?,
                None => 20.0,
            };
            let bore = match bore_radius {
                Some(e) => e.eval(vars)?,
                None => 0.0,
            };
            let clr = match clearance {
                Some(e) => e.eval(vars)?,
                None => 0.25,
            };
            let orr = match outer_ring_radius {
                Some(e) => Some(e.eval(vars)?),
                None => None,
            };
            let phase = match phase_deg {
                Some(e) => e.eval(vars)?,
                None => 0.0,
            };
            primitives::spur_gear(
                z,
                m,
                h,
                pa,
                bore,
                clr,
                internal.unwrap_or(false),
                orr,
                phase,
            )
        }
        ShapeNode::LBracket {
            arm_length,
            arm_height,
            width,
            thickness,
            rib_thickness,
        } => primitives::l_bracket(
            arm_length.eval(vars)?,
            arm_height.eval(vars)?,
            width.eval(vars)?,
            thickness.eval(vars)?,
            rib_thickness.eval(vars)?,
        ),
        ShapeNode::Rib {
            length,
            height,
            thickness,
        } => primitives::rib(length.eval(vars)?, height.eval(vars)?, thickness.eval(vars)?),
        ShapeNode::ClampProfile {
            desk_thickness,
            width,
            wall,
            hook_drop,
            hook_depth,
        } => primitives::clamp_profile(
            desk_thickness.eval(vars)?,
            width.eval(vars)?,
            wall.eval(vars)?,
            hook_drop.eval(vars)?,
            hook_depth.eval(vars)?,
        ),
        ShapeNode::PhoneStandProfile {
            phone_width,
            tilt_deg,
            slot_depth,
            cable_notch,
            wall,
        } => primitives::phone_stand_profile(
            phone_width.eval(vars)?,
            tilt_deg.eval(vars)?,
            slot_depth.eval(vars)?,
            cable_notch.eval(vars)?,
            wall.eval(vars)?,
        ),
        ShapeNode::CableCombProfile {
            slots,
            cable_dia,
            desk_thickness,
            wall,
        } => primitives::cable_comb_profile(
            slots.eval(vars)?.round().max(2.0) as usize,
            cable_dia.eval(vars)?,
            desk_thickness.eval(vars)?,
            wall.eval(vars)?,
        ),

        ShapeNode::Translate { offset, child } => {
            let m = eval_shape(child, vars)?;
            Ok(m.translate(
                offset[0].eval(vars)?,
                offset[1].eval(vars)?,
                offset[2].eval(vars)?,
            ))
        }
        ShapeNode::RotateDeg { angles, child } => {
            let m = eval_shape(child, vars)?;
            let mat = Mat4::rotation_euler_deg(
                angles[0].eval(vars)?,
                angles[1].eval(vars)?,
                angles[2].eval(vars)?,
            );
            Ok(m.transform(&mat))
        }
        ShapeNode::Scale { factors, child } => {
            let m = eval_shape(child, vars)?;
            let mat = Mat4::scale(
                factors[0].eval(vars)?,
                factors[1].eval(vars)?,
                factors[2].eval(vars)?,
            );
            Ok(m.transform(&mat))
        }
        ShapeNode::Mirror { normal, child } => {
            let m = eval_shape(child, vars)?;
            let mat = Mat4::mirror(Vec3::new(
                normal[0].eval(vars)?,
                normal[1].eval(vars)?,
                normal[2].eval(vars)?,
            ));
            Ok(m.transform(&mat))
        }

        ShapeNode::Union { children } => {
            if children.is_empty() {
                return Err(KerfError::Geometry("union requires at least 1 child".into()));
            }
            let mut acc = eval_shape(&children[0], vars)?;
            for ch in &children[1..] {
                let rhs = eval_shape(ch, vars)?;
                acc = csg_union(&acc, &rhs);
            }
            Ok(acc)
        }
        ShapeNode::Difference { children } => {
            if children.is_empty() {
                return Err(KerfError::Geometry(
                    "difference requires at least 1 child".into(),
                ));
            }
            let mut acc = eval_shape(&children[0], vars)?;
            for ch in &children[1..] {
                let rhs = eval_shape(ch, vars)?;
                acc = csg_difference(&acc, &rhs);
            }
            Ok(acc)
        }
        ShapeNode::Intersection { children } => {
            if children.is_empty() {
                return Err(KerfError::Geometry(
                    "intersection requires at least 1 child".into(),
                ));
            }
            let mut acc = eval_shape(&children[0], vars)?;
            for ch in &children[1..] {
                let rhs = eval_shape(ch, vars)?;
                acc = csg_intersection(&acc, &rhs);
            }
            Ok(acc)
        }
    }
}

// ============================================================================
// Pure-Rust Arithmetic Expression Evaluator for Parametric Recipes
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Comma,
}

fn tokenize(input: &str) -> Result<Vec<Token>> {
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut tokens = Vec::new();
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                let c = bytes[i] as char;
                if c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' {
                    if (c == 'e' || c == 'E')
                        && i + 1 < bytes.len()
                        && (bytes[i + 1] == b'+' || bytes[i + 1] == b'-')
                    {
                        i += 2;
                        continue;
                    }
                    i += 1;
                } else {
                    break;
                }
            }
            let s = &input[start..i];
            let n: f64 = s.parse().map_err(|_| KerfError::ExprEval {
                expr: input.to_string(),
                reason: format!("invalid number '{s}'"),
            })?;
            tokens.push(Token::Num(n));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                let c = bytes[i] as char;
                if c.is_ascii_alphanumeric() || c == '_' {
                    i += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token::Ident(input[start..i].to_string()));
            continue;
        }
        let tok = match ch {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            _ => {
                return Err(KerfError::ExprEval {
                    expr: input.to_string(),
                    reason: format!("unexpected character '{ch}'"),
                });
            }
        };
        tokens.push(tok);
        i += 1;
    }
    Ok(tokens)
}

struct Parser<'a> {
    src: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    vars: &'a HashMap<String, f64>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn parse_add(&mut self) -> Result<f64> {
        let mut lhs = self.parse_mul()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.next();
                    lhs += self.parse_mul()?;
                }
                Token::Minus => {
                    self.next();
                    lhs -= self.parse_mul()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<f64> {
        let mut lhs = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.next();
                    lhs *= self.parse_unary()?;
                }
                Token::Slash => {
                    self.next();
                    let rhs = self.parse_unary()?;
                    if rhs.abs() < 1e-12 {
                        return Err(KerfError::ExprEval {
                            expr: self.src.to_string(),
                            reason: "division by zero".into(),
                        });
                    }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<f64> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.next();
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<f64> {
        match self.next() {
            Some(Token::Num(n)) => Ok(n),
            Some(Token::LParen) => {
                let val = self.parse_add()?;
                if self.next() != Some(Token::RParen) {
                    return Err(KerfError::ExprEval {
                        expr: self.src.to_string(),
                        reason: "expected ')'".into(),
                    });
                }
                Ok(val)
            }
            Some(Token::Ident(name)) => {
                if self.peek() == Some(&Token::LParen) {
                    self.next();
                    let mut args = Vec::new();
                    if self.peek() != Some(&Token::RParen) {
                        loop {
                            args.push(self.parse_add()?);
                            if self.peek() == Some(&Token::Comma) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if self.next() != Some(Token::RParen) {
                        return Err(KerfError::ExprEval {
                            expr: self.src.to_string(),
                            reason: format!("unclosed call to '{name}'"),
                        });
                    }
                    eval_builtin_fn(&name, &args, self.src)
                } else {
                    match name.as_str() {
                        "pi" | "PI" => Ok(PI),
                        "tau" | "TAU" => Ok(TAU),
                        _ => self.vars.get(&name).copied().ok_or_else(|| {
                            KerfError::ExprEval {
                                expr: self.src.to_string(),
                                reason: format!("unknown parameter '{name}'"),
                            }
                        }),
                    }
                }
            }
            other => Err(KerfError::ExprEval {
                expr: self.src.to_string(),
                reason: format!("unexpected token {other:?}"),
            }),
        }
    }
}

fn eval_builtin_fn(name: &str, args: &[f64], src: &str) -> Result<f64> {
    let err = |msg: &str| KerfError::ExprEval {
        expr: src.to_string(),
        reason: format!("{name}: {msg}"),
    };
    match (name, args.len()) {
        ("abs", 1) => Ok(args[0].abs()),
        ("sqrt", 1) => Ok(args[0].max(0.0).sqrt()),
        ("sin", 1) => Ok(args[0].sin()),
        ("cos", 1) => Ok(args[0].cos()),
        ("tan", 1) => Ok(args[0].tan()),
        ("rad", 1) => Ok(args[0].to_radians()),
        ("deg", 1) => Ok(args[0].to_degrees()),
        ("floor", 1) => Ok(args[0].floor()),
        ("ceil", 1) => Ok(args[0].ceil()),
        ("round", 1) => Ok(args[0].round()),
        ("min", 2) => Ok(args[0].min(args[1])),
        ("max", 2) => Ok(args[0].max(args[1])),
        ("clamp", 3) => Ok(args[0].clamp(args[1], args[2])),
        _ => Err(err("unknown function or wrong arity")),
    }
}

pub fn eval_expr(expr: &str, vars: &HashMap<String, f64>) -> Result<f64> {
    let tokens = tokenize(expr)?;
    if tokens.is_empty() {
        return Err(KerfError::ExprEval {
            expr: expr.to_string(),
            reason: "empty expression".into(),
        });
    }
    let mut parser = Parser {
        src: expr,
        tokens,
        pos: 0,
        vars,
    };
    let val = parser.parse_add()?;
    if parser.pos != parser.tokens.len() {
        return Err(KerfError::ExprEval {
            expr: expr.to_string(),
            reason: "trailing tokens after expression".into(),
        });
    }
    if !val.is_finite() {
        return Err(KerfError::ExprEval {
            expr: expr.to_string(),
            reason: "expression evaluated to non-finite number".into(),
        });
    }
    Ok(val)
}
