use crate::error::{KerfError, Result};
use crate::recipe::Recipe;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetSummary {
    pub id: String,
    pub title: String,
    pub description: String,
    pub part_count: usize,
    pub param_names: Vec<String>,
    pub has_motion: bool,
}

pub const PRESET_IDS: &[&str] = &[
    "desk-hook",
    "phone-stand",
    "planetary-gear",
    "hinge-box",
    "cable-comb",
    "shelf-bracket",
];

pub fn preset_toml(id: &str) -> Result<&'static str> {
    match id {
        "desk-hook" => Ok(DESK_HOOK_TOML),
        "phone-stand" => Ok(PHONE_STAND_TOML),
        "planetary-gear" => Ok(PLANETARY_GEAR_TOML),
        "hinge-box" => Ok(HINGE_BOX_TOML),
        "cable-comb" => Ok(CABLE_COMB_TOML),
        "shelf-bracket" => Ok(SHELF_BRACKET_TOML),
        _ => Err(KerfError::UnknownPreset(id.to_string())),
    }
}

pub fn load_preset_recipe(id: &str) -> Result<Recipe> {
    let src = preset_toml(id)?;
    Recipe::from_toml(src)
}

pub fn list_presets() -> Vec<PresetSummary> {
    PRESET_IDS
        .iter()
        .filter_map(|&id| {
            let r = load_preset_recipe(id).ok()?;
            let has_motion = r.parts.iter().any(|p| p.motion.is_some());
            Some(PresetSummary {
                id: r.name,
                title: r.title,
                description: r.description,
                part_count: r.parts.len(),
                param_names: r.params.keys().cloned().collect(),
                has_motion,
            })
        })
        .collect()
}

// ============================================================================
// 1. Heavy-Duty Desk Backpack Hook
// ============================================================================
pub const DESK_HOOK_TOML: &str = r##"name = "desk-hook"
title = "Heavy-Duty Desk Backpack Hook"
description = "Gusseted C-clamp desk hook with curved J-hook cradle, oriented flat on the print bed for maximum layer-line tensile strength and zero supports."
units = "mm"
author_note = "Print flat on its side with 4 perimeters and 35% gyroid infill in PETG or PLA+."

[params.desk_thickness_mm]
default = 28.0
min = 12.0
max = 60.0
step = 1.0
unit = "mm"
label = "Desk Thickness"

[params.width_mm]
default = 26.0
min = 14.0
max = 50.0
step = 1.0
unit = "mm"
label = "Hook Width"

[params.wall_mm]
default = 6.5
min = 4.0
max = 12.0
step = 0.5
unit = "mm"
label = "Wall Thickness"

[params.hook_drop_mm]
default = 56.0
min = 32.0
max = 100.0
step = 1.0
unit = "mm"
label = "Hook Drop"

[params.hook_depth_mm]
default = 34.0
min = 20.0
max = 60.0
step = 1.0
unit = "mm"
label = "Hook Cradle Depth"

[[parts]]
id = "hook_body"
name = "Desk Backpack Hook"
color = "#E06D3B"
material = "petg"

[parts.shape]
op = "clamp_profile"
desk_thickness = "desk_thickness_mm"
width = "width_mm"
wall = "wall_mm"
hook_drop = "hook_drop_mm"
hook_depth = "hook_depth_mm"
"##;

// ============================================================================
// 2. Retro Terminal Phone Stand
// ============================================================================
pub const PHONE_STAND_TOML: &str = r##"name = "phone-stand"
title = "Retro Terminal Phone Stand"
description = "Angled desktop phone cradle with retro CRT-style housing, front retention lip, stabilizing rear base, and self-supporting USB-C cable pass-through channel."
units = "mm"
author_note = "Prints upright on its flat base without supports."

[params.phone_width_mm]
default = 78.0
min = 55.0
max = 110.0
step = 1.0
unit = "mm"
label = "Stand Width"

[params.tilt_deg]
default = 68.0
min = 52.0
max = 82.0
step = 1.0
unit = "deg"
label = "Viewing Tilt"

[params.slot_depth_mm]
default = 14.0
min = 9.0
max = 24.0
step = 0.5
unit = "mm"
label = "Phone Slot Depth"

[params.cable_notch_mm]
default = 16.0
min = 8.0
max = 28.0
step = 1.0
unit = "mm"
label = "Cable Channel Width"

[params.wall_mm]
default = 5.0
min = 3.0
max = 10.0
step = 0.5
unit = "mm"
label = "Wall Thickness"

[[parts]]
id = "stand_body"
name = "Terminal Cradle"
color = "#D9CBB8"
material = "pla"

[parts.shape]
op = "phone_stand_profile"
phone_width = "phone_width_mm"
tilt_deg = "tilt_deg"
slot_depth = "slot_depth_mm"
cable_notch = "cable_notch_mm"
wall = "wall_mm"
"##;

// ============================================================================
// 3. Print-in-Place Planetary Gearbox (5 meshing parts + spin motion ratios)
// ============================================================================
// Z_sun = 12, Z_planet = 9, Z_ring = 30 -> (12 + 30) / 3 = 14 (exact 3-planet symmetry!)
// Orbit radius = m * (12 + 9) / 2 = 10.5 * m
pub const PLANETARY_GEAR_TOML: &str = r##"name = "planetary-gear"
title = "Print-in-Place Planetary Gearbox"
description = "Five-part meshing planetary gearset (12T sun, three 9T planets, 30T internal ring gear) with tunable print-in-place tooth clearance and kinematic spin ratios."
units = "mm"
author_note = "Print flat at 0.2 mm layer height with 0.35 mm default clearance; break free with a gentle twist."

[params.module_mm]
default = 2.0
min = 1.2
max = 3.5
step = 0.1
unit = "mm"
label = "Gear Module"

[params.height_mm]
default = 12.0
min = 6.0
max = 24.0
step = 1.0
unit = "mm"
label = "Gear Height"

[params.clearance_mm]
default = 0.35
min = 0.15
max = 0.80
step = 0.05
unit = "mm"
label = "Tooth Clearance"

[[parts]]
id = "sun_gear"
name = "Sun Gear (12T)"
color = "#E63946"
material = "pla"

[parts.motion]
type = "spin"
pivot = [0.0, 0.0, "height_mm * 0.5"]
axis = [0.0, 0.0, 1.0]
gear_ratio = 1.0

[parts.shape]
op = "spur_gear"
teeth = 12
module = "module_mm"
height = "height_mm"
bore_radius = "module_mm * 2.2"
clearance = "clearance_mm"
phase_deg = 0.0

[[parts]]
id = "planet_1"
name = "Planet Gear 1 (9T)"
color = "#457B9D"
material = "pla"

[parts.motion]
type = "spin"
pivot = ["10.5 * module_mm", 0.0, "height_mm * 0.5"]
axis = [0.0, 0.0, 1.0]
gear_ratio = -1.3333333333

[parts.shape]
op = "translate"
offset = ["10.5 * module_mm", 0.0, 0.0]

[parts.shape.child]
op = "spur_gear"
teeth = 9
module = "module_mm"
height = "height_mm"
bore_radius = "module_mm * 1.5"
clearance = "clearance_mm"
phase_deg = 20.0

[[parts]]
id = "planet_2"
name = "Planet Gear 2 (9T)"
color = "#2A9D8F"
material = "pla"

[parts.motion]
type = "spin"
pivot = ["-5.25 * module_mm", "9.0932667397 * module_mm", "height_mm * 0.5"]
axis = [0.0, 0.0, 1.0]
gear_ratio = -1.3333333333

[parts.shape]
op = "translate"
offset = ["-5.25 * module_mm", "9.0932667397 * module_mm", 0.0]

[parts.shape.child]
op = "spur_gear"
teeth = 9
module = "module_mm"
height = "height_mm"
bore_radius = "module_mm * 1.5"
clearance = "clearance_mm"
phase_deg = 20.0

[[parts]]
id = "planet_3"
name = "Planet Gear 3 (9T)"
color = "#E9C46A"
material = "pla"

[parts.motion]
type = "spin"
pivot = ["-5.25 * module_mm", "-9.0932667397 * module_mm", "height_mm * 0.5"]
axis = [0.0, 0.0, 1.0]
gear_ratio = -1.3333333333

[parts.shape]
op = "translate"
offset = ["-5.25 * module_mm", "-9.0932667397 * module_mm", 0.0]

[parts.shape.child]
op = "spur_gear"
teeth = 9
module = "module_mm"
height = "height_mm"
bore_radius = "module_mm * 1.5"
clearance = "clearance_mm"
phase_deg = 20.0

[[parts]]
id = "ring_gear"
name = "Internal Ring Gear (30T)"
color = "#264653"
material = "pla"

[parts.motion]
type = "spin"
pivot = [0.0, 0.0, "height_mm * 0.5"]
axis = [0.0, 0.0, 1.0]
gear_ratio = -0.4

[parts.shape]
op = "spur_gear"
teeth = 30
module = "module_mm"
height = "height_mm"
clearance = "clearance_mm"
internal = true
phase_deg = 6.0
"##;

// ============================================================================
// 4. Snap-Fit Articulated Box & Lid (3 parts + hinge motion metadata)
// ============================================================================
pub const HINGE_BOX_TOML: &str = r##"name = "hinge-box"
title = "Snap-Fit Articulated Box & Lid"
description = "Three-part parametric storage enclosure with integrated rear hinge knuckles, removable hinge pin, front snap-latch catch, and articulated lid motion."
units = "mm"
author_note = "Print base and lid flat; slide the hinge pin through the rear knuckles."

[params.length_mm]
default = 76.0
min = 44.0
max = 140.0
step = 2.0
unit = "mm"
label = "Box Length"

[params.width_mm]
default = 52.0
min = 32.0
max = 100.0
step = 2.0
unit = "mm"
label = "Box Width"

[params.height_mm]
default = 28.0
min = 18.0
max = 60.0
step = 2.0
unit = "mm"
label = "Total Height"

[params.wall_mm]
default = 2.8
min = 1.8
max = 5.0
step = 0.2
unit = "mm"
label = "Wall Thickness"

[params.clearance_mm]
default = 0.35
min = 0.15
max = 0.80
step = 0.05
unit = "mm"
label = "Hinge Clearance"

[[parts]]
id = "base"
name = "Box Base"
color = "#3D5A80"
material = "pla"

[parts.shape]
op = "union"

[[parts.shape.children]]
op = "hollow_box"
size = ["length_mm", "width_mm", "height_mm * 0.72"]
wall = "wall_mm"
floor = "wall_mm"

# Left rear hinge knuckle on base
[[parts.shape.children]]
op = "translate"
offset = ["-length_mm * 0.30", "width_mm * 0.5 + wall_mm * 0.8", "height_mm * 0.72"]

[parts.shape.children.child]
op = "rotate_deg"
angles = [0.0, 90.0, 0.0]

[parts.shape.children.child.child]
op = "tube"
outer_radius = "wall_mm * 1.45"
inner_radius = "wall_mm * 0.65 + clearance_mm"
height = "length_mm * 0.22"
segments = 24

# Right rear hinge knuckle on base
[[parts.shape.children]]
op = "translate"
offset = ["length_mm * 0.30", "width_mm * 0.5 + wall_mm * 0.8", "height_mm * 0.72"]

[parts.shape.children.child]
op = "rotate_deg"
angles = [0.0, 90.0, 0.0]

[parts.shape.children.child.child]
op = "tube"
outer_radius = "wall_mm * 1.45"
inner_radius = "wall_mm * 0.65 + clearance_mm"
height = "length_mm * 0.22"
segments = 24

# Front snap-latch catch ridge on base
[[parts.shape.children]]
op = "translate"
offset = [0.0, "-width_mm * 0.5 - wall_mm * 0.35", "height_mm * 0.62"]

[parts.shape.children.child]
op = "box"
size = ["length_mm * 0.24", "wall_mm * 1.0", "wall_mm * 1.2"]

[[parts]]
id = "lid"
name = "Articulated Lid"
color = "#98C1D9"
material = "pla"

[parts.motion]
type = "hinge"
pivot = [0.0, "width_mm * 0.5 + wall_mm * 0.8", "height_mm * 0.72"]
axis = [-1.0, 0.0, 0.0]
min_deg = 0.0
max_deg = 110.0

[parts.shape]
op = "union"

# Inverted hollow lid shell resting cleanly above the base rim
[[parts.shape.children]]
op = "translate"
offset = [0.0, 0.0, "height_mm"]

[parts.shape.children.child]
op = "rotate_deg"
angles = [180.0, 0.0, 0.0]

[parts.shape.children.child.child]
op = "hollow_box"
size = ["length_mm", "width_mm", "height_mm * 0.28 - clearance_mm * 0.5"]
wall = "wall_mm"
floor = "wall_mm"

# Center rear hinge knuckle on lid (mates between base knuckles)
[[parts.shape.children]]
op = "translate"
offset = [0.0, "width_mm * 0.5 + wall_mm * 0.8", "height_mm * 0.72"]

[parts.shape.children.child]
op = "rotate_deg"
angles = [0.0, 90.0, 0.0]

[parts.shape.children.child.child]
op = "tube"
outer_radius = "wall_mm * 1.45"
inner_radius = "wall_mm * 0.65 + clearance_mm"
height = "length_mm * 0.34 - clearance_mm * 2.0"
segments = 24

# Front snap-fit latch tab on lid
[[parts.shape.children]]
op = "translate"
offset = [0.0, "-width_mm * 0.5 - wall_mm * 0.45", "height_mm * 0.72"]

[parts.shape.children.child]
op = "box"
size = ["length_mm * 0.20", "wall_mm * 0.9", "height_mm * 0.16"]

[[parts]]
id = "hinge_pin"
name = "Hinge Pin"
color = "#EE6C4D"
material = "petg"

[parts.shape]
op = "translate"
offset = [0.0, "width_mm * 0.5 + wall_mm * 0.8", "height_mm * 0.72"]

[parts.shape.child]
op = "rotate_deg"
angles = [0.0, 90.0, 0.0]

[parts.shape.child.child]
op = "cylinder"
radius = "wall_mm * 0.62"
height = "length_mm * 0.84"
segments = 24
"##;

// ============================================================================
// 5. Under-Desk Clamp Cable Organizer
// ============================================================================
pub const CABLE_COMB_TOML: &str = r##"name = "cable-comb"
title = "Under-Desk Clamp Cable Organizer"
description = "Multi-slot keyhole cable comb seamlessly fused to an under-desk C-clamp body to route USB-C, power, and display cables neatly along any desk edge."
units = "mm"
author_note = "Print with 3+ perimeters in PETG or PLA+; slots include a gentle snap-retention neck."

[params.slots]
default = 5.0
min = 2.0
max = 10.0
step = 1.0
unit = "count"
label = "Cable Slots"

[params.cable_dia_mm]
default = 6.5
min = 3.5
max = 12.0
step = 0.5
unit = "mm"
label = "Cable Diameter"

[params.desk_thickness_mm]
default = 26.0
min = 12.0
max = 50.0
step = 1.0
unit = "mm"
label = "Desk Thickness"

[params.wall_mm]
default = 4.5
min = 3.0
max = 8.0
step = 0.5
unit = "mm"
label = "Wall Thickness"

[[parts]]
id = "comb_clamp"
name = "Cable Comb & Clamp"
color = "#2A9D8F"
material = "petg"

[parts.shape]
op = "cable_comb_profile"
slots = "slots"
cable_dia = "cable_dia_mm"
desk_thickness = "desk_thickness_mm"
wall = "wall_mm"
"##;

// ============================================================================
// 6. Ribbed Structural Wall L-Bracket
// ============================================================================
pub const SHELF_BRACKET_TOML: &str = r##"name = "shelf-bracket"
title = "Ribbed Structural Wall L-Bracket"
description = "Heavy-duty cantilevered wall shelf L-bracket featuring mounting flanges, a central diagonal structural gusset rib, and counterbored fastener holes."
units = "mm"
author_note = "Print on its side or horizontal flange with 5 perimeters and 40%+ gyroid infill in PETG/ASA."

[params.arm_length_mm]
default = 110.0
min = 50.0
max = 200.0
step = 5.0
unit = "mm"
label = "Shelf Arm Length"

[params.arm_height_mm]
default = 95.0
min = 50.0
max = 180.0
step = 5.0
unit = "mm"
label = "Wall Flange Height"

[params.width_mm]
default = 28.0
min = 16.0
max = 60.0
step = 2.0
unit = "mm"
label = "Bracket Width"

[params.thickness_mm]
default = 7.0
min = 4.0
max = 14.0
step = 0.5
unit = "mm"
label = "Flange Thickness"

[params.rib_thickness_mm]
default = 6.0
min = 3.0
max = 14.0
step = 0.5
unit = "mm"
label = "Gusset Rib Thickness"

[[parts]]
id = "bracket_body"
name = "Ribbed Shelf L-Bracket"
color = "#F4A261"
material = "petg"

[parts.shape]
op = "l_bracket"
arm_length = "arm_length_mm"
arm_height = "arm_height_mm"
width = "width_mm"
thickness = "thickness_mm"
rib_thickness = "rib_thickness_mm"
"##;
