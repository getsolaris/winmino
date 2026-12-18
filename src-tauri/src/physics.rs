use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use rapier2d::prelude::*;

use crate::models::{
    ClackEvent, CourseDocument, CourseItem, DominoKind, DominoRenderState, GravityPreset, Ledge,
    PlaceableKind, RunStats, WindowMotionMode, COURSE_SCHEMA_VERSION, MAX_COURSE_ITEMS,
    PIXELS_PER_METER,
};
use crate::platform::DisplayBounds;

const LEDGE_HALF_THICKNESS_PX: f32 = 4.0;
const SNAP_VERTICAL_TOLERANCE_PX: f32 = 85.0;
const SNAP_HORIZONTAL_MARGIN_PX: f32 = 16.0;
const MAX_CLACKS_PER_FRAME: usize = 8;

pub const RAMP_TILT_RAD: f32 = 0.28;
pub const SEESAW_FULCRUM_HEIGHT_PX: f32 = 24.0;
const SEESAW_MAX_ANGLE_RAD: f32 = 0.34;
const MARBLE_RADIUS_PX: f32 = 12.0;
const MARBLE_PUSH_IMPULSE: f32 = 0.95;
const TRAMPOLINE_LAUNCH_VY_MPS: f32 = -6.8;
const TRAMPOLINE_LAUNCH_VX_MPS: f32 = 4.2;
const TRAMPOLINE_COOLDOWN_SECS: f32 = 0.16;
const PORTAL_COOLDOWN_SECS: f32 = 0.35;
const PORTAL_MIN_EXIT_SPEED_MPS: f32 = 3.8;
const PORTAL_EXIT_OFFSET_PX: f32 = 24.0;
const AUTO_SLOWMO_DURATION_SECS: f32 = 0.45;
const AUTO_SLOWMO_TIME_SCALE: f32 = 0.36;

#[inline]
fn to_meters(px: f32) -> f32 {
    px / PIXELS_PER_METER
}

#[inline]
fn to_px(m: f32) -> f32 {
    m * PIXELS_PER_METER
}

#[inline]
fn normalize_dir(direction: i8) -> i8 {
    if direction < 0 {
        -1
    } else {
        1
    }
}

#[inline]
fn ramp_bottom_offset_px() -> f32 {
    let (w, h) = PlaceableKind::Ramp.dimensions_px();
    (w * 0.5) * RAMP_TILT_RAD.sin() + (h * 0.5) * RAMP_TILT_RAD.cos()
}

#[derive(Debug, Clone)]
pub struct ItemBlueprint {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub kind: PlaceableKind,
    pub direction: i8,
    pub attached_window_id: Option<u32>,
}

struct ItemEntry {
    id: u64,
    kind: PlaceableKind,
    direction: i8,
    body_handle: RigidBodyHandle,
    collider_handle: ColliderHandle,
    anchor_handle: Option<RigidBodyHandle>,
    #[allow(dead_code)]
    joint_handle: Option<ImpulseJointHandle>,
    attached_window_id: Option<u32>,
    bounce: f32,
}

struct LedgeEntry {
    body_handle: RigidBodyHandle,
    ledge_index: usize,
}

#[derive(Default)]
struct ContactCollector {
    impulses: Mutex<Vec<(ColliderHandle, ColliderHandle, f32)>>,
    started_contacts: Mutex<Vec<(ColliderHandle, ColliderHandle)>>,
}

impl ContactCollector {
    fn drain_impulses(&self) -> Vec<(ColliderHandle, ColliderHandle, f32)> {
        let mut guard = self.impulses.lock().expect("contact collector mutex");
        std::mem::take(&mut *guard)
    }

    fn drain_started(&self) -> Vec<(ColliderHandle, ColliderHandle)> {
        let mut guard = self
            .started_contacts
            .lock()
            .expect("started contacts mutex");
        std::mem::take(&mut *guard)
    }
}

impl EventHandler for ContactCollector {
    fn handle_collision_event(
        &self,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        event: CollisionEvent,
        _contact_pair: Option<&ContactPair>,
    ) {
        if let CollisionEvent::Started(c1, c2, _) = event {
            if let Ok(mut guard) = self.started_contacts.lock() {
                guard.push((c1, c2));
            }
        }
    }

    fn handle_contact_force_event(
        &self,
        dt: Real,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        contact_pair: &ContactPair,
        total_force_magnitude: Real,
    ) {
        let impulse = total_force_magnitude * dt;
        if impulse > 0.045 {
            if let Ok(mut guard) = self.impulses.lock() {
                guard.push((contact_pair.collider1, contact_pair.collider2, impulse));
            }
        }
    }
}

pub struct PhysicsWorld {
    pipeline: PhysicsPipeline,
    island_manager: IslandManager,
    broad_phase: DefaultBroadPhase,
    narrow_phase: NarrowPhase,
    bodies: RigidBodySet,
    colliders: ColliderSet,
    impulse_joints: ImpulseJointSet,
    multibody_joints: MultibodyJointSet,
    ccd_solver: CCDSolver,
    integration_parameters: IntegrationParameters,

    items: Vec<ItemEntry>,
    ledge_bodies: Vec<LedgeEntry>,
    ledges: Vec<Ledge>,
    ledge_signature: Vec<(u32, i32, i32, i32)>,

    next_item_id: u64,
    snapshot: Vec<ItemBlueprint>,
    simulation_started: bool,
    gravity_preset: GravityPreset,
    window_motion_mode: WindowMotionMode,
    auto_slow_mo: bool,
    highlight_slowmo_remaining: f32,
    trampoline_cooldowns: HashMap<(u64, u64), f32>,
    portal_cooldowns: HashMap<(u64, u64), f32>,
    goal_reached: bool,
    goal_reached_seq: u32,
    chain_elapsed_secs: f32,
}

impl PhysicsWorld {
    pub fn new() -> Self {
        let integration_parameters = IntegrationParameters {
            dt: 1.0 / 60.0,
            max_ccd_substeps: 4,
            ..Default::default()
        };

        Self {
            pipeline: PhysicsPipeline::new(),
            island_manager: IslandManager::new(),
            broad_phase: DefaultBroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            impulse_joints: ImpulseJointSet::new(),
            multibody_joints: MultibodyJointSet::new(),
            ccd_solver: CCDSolver::new(),
            integration_parameters,
            items: Vec::new(),
            ledge_bodies: Vec::new(),
            ledges: Vec::new(),
            ledge_signature: Vec::new(),
            next_item_id: 1,
            snapshot: Vec::new(),
            simulation_started: false,
            gravity_preset: GravityPreset::Earth,
            window_motion_mode: WindowMotionMode::Attach,
            auto_slow_mo: false,
            highlight_slowmo_remaining: 0.0,
            trampoline_cooldowns: HashMap::new(),
            portal_cooldowns: HashMap::new(),
            goal_reached: false,
            goal_reached_seq: 0,
            chain_elapsed_secs: 0.0,
        }
    }

    pub fn set_gravity(&mut self, preset: GravityPreset) {
        self.gravity_preset = preset;
    }

    pub fn set_auto_slow_mo(&mut self, enabled: bool) {
        self.auto_slow_mo = enabled;
        if !enabled {
            self.highlight_slowmo_remaining = 0.0;
        }
    }

    pub fn is_simulation_started(&self) -> bool {
        self.simulation_started
    }

    pub fn run_stats(&self) -> RunStats {
        let mut total_dominoes = 0usize;
        let mut fallen_count = 0usize;
        for entry in &self.items {
            if entry.kind.as_domino().is_some() {
                total_dominoes += 1;
                if let Some(rb) = self.bodies.get(entry.body_handle) {
                    if rb.rotation().angle().abs() >= 0.45 {
                        fallen_count += 1;
                    }
                }
            }
        }
        RunStats {
            fallen_count,
            total_dominoes,
            chain_elapsed_secs: self.chain_elapsed_secs,
            goal_reached: self.goal_reached,
            goal_reached_seq: self.goal_reached_seq,
            slowmo_active: self.highlight_slowmo_remaining > 0.0,
        }
    }

    fn trigger_highlight_slowmo(&mut self) {
        if self.auto_slow_mo && self.gravity_preset != GravityPreset::SlowMo {
            self.highlight_slowmo_remaining = AUTO_SLOWMO_DURATION_SECS;
        }
    }

    pub fn set_window_motion_mode(&mut self, mode: WindowMotionMode) {
        self.window_motion_mode = mode;
        if mode == WindowMotionMode::Attach {
            for ledge_body in &self.ledge_bodies {
                if let Some(rb) = self.bodies.get_mut(ledge_body.body_handle) {
                    rb.set_linvel(vector![0.0, 0.0], true);
                }
            }
            self.rebuild_ledge_colliders();
        }
    }

    pub fn domino_count(&self) -> usize {
        self.items.len()
    }

    pub fn can_replay(&self) -> bool {
        !self.snapshot.is_empty()
    }

    pub fn ledges(&self) -> &[Ledge] {
        &self.ledges
    }

    pub fn is_simulation_active(&self) -> bool {
        self.items.iter().any(|entry| {
            if !entry.kind.is_dynamic() {
                return entry.bounce > 0.05;
            }
            self.bodies.get(entry.body_handle).is_some_and(|rb| {
                !rb.is_sleeping() && (rb.linvel().norm() > 0.08 || rb.angvel().abs() > 0.12)
            })
        })
    }

    pub fn sync_ledges(&mut self, ledges: Vec<Ledge>, deltas: &HashMap<u32, (f32, f32)>) {
        if self.window_motion_mode == WindowMotionMode::Attach && !deltas.is_empty() {
            for entry in &self.items {
                let Some(win_id) = entry.attached_window_id else {
                    continue;
                };
                let Some(&(dx, dy)) = deltas.get(&win_id) else {
                    continue;
                };
                let should_move = match entry.kind {
                    PlaceableKind::Ramp
                    | PlaceableKind::Trampoline
                    | PlaceableKind::Seesaw
                    | PlaceableKind::Spinner
                    | PlaceableKind::Portal
                    | PlaceableKind::GoalBell => true,
                    PlaceableKind::Marble => !self.simulation_started,
                    PlaceableKind::Classic
                    | PlaceableKind::HeavySteel
                    | PlaceableKind::LightNeon => self
                        .bodies
                        .get(entry.body_handle)
                        .is_some_and(|rb| rb.rotation().angle().abs() < 0.25),
                };

                if should_move {
                    if let Some(anchor) = entry.anchor_handle {
                        if let Some(arb) = self.bodies.get_mut(anchor) {
                            let pos = *arb.translation();
                            arb.set_translation(
                                vector![pos.x + to_meters(dx), pos.y + to_meters(dy)],
                                true,
                            );
                        }
                    }
                    if let Some(rb) = self.bodies.get_mut(entry.body_handle) {
                        let pos = *rb.translation();
                        rb.set_translation(
                            vector![pos.x + to_meters(dx), pos.y + to_meters(dy)],
                            true,
                        );
                    }
                }
            }
            if !self.simulation_started {
                for bp in &mut self.snapshot {
                    if let Some(win_id) = bp.attached_window_id {
                        if let Some(&(dx, dy)) = deltas.get(&win_id) {
                            bp.x += dx;
                            bp.y += dy;
                        }
                    }
                }
            }
        }

        let new_sig: Vec<(u32, i32, i32, i32)> = ledges
            .iter()
            .map(|l| {
                (
                    l.window_id,
                    l.x1.round() as i32,
                    l.x2.round() as i32,
                    l.y.round() as i32,
                )
            })
            .collect();

        let geometry_changed = new_sig != self.ledge_signature;
        self.ledges = ledges;

        if geometry_changed {
            self.rebuild_ledge_colliders();
            self.ledge_signature = new_sig;
            for entry in &self.items {
                if entry.kind.is_dynamic() {
                    if let Some(rb) = self.bodies.get_mut(entry.body_handle) {
                        rb.wake_up(true);
                    }
                }
            }
        }

        if self.window_motion_mode == WindowMotionMode::Inertia {
            for ledge_body in &self.ledge_bodies {
                if let (Some(rb), Some(ledge)) = (
                    self.bodies.get_mut(ledge_body.body_handle),
                    self.ledges.get(ledge_body.ledge_index),
                ) {
                    let cx = (ledge.x1 + ledge.x2) * 0.5;
                    let cy = ledge.y + LEDGE_HALF_THICKNESS_PX;
                    rb.set_translation(vector![to_meters(cx), to_meters(cy)], true);
                    rb.set_linvel(vector![to_meters(ledge.vx), to_meters(ledge.vy)], true);
                }
            }
        }
    }

    fn rebuild_ledge_colliders(&mut self) {
        for old in self.ledge_bodies.drain(..) {
            self.bodies.remove(
                old.body_handle,
                &mut self.island_manager,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody_joints,
                true,
            );
        }

        for (ledge_index, ledge) in self.ledges.iter().enumerate() {
            let width = ledge.width();
            if width < 4.0 {
                continue;
            }
            let cx = (ledge.x1 + ledge.x2) * 0.5;
            let cy = ledge.y + LEDGE_HALF_THICKNESS_PX;

            let body = RigidBodyBuilder::kinematic_velocity_based()
                .translation(vector![to_meters(cx), to_meters(cy)])
                .build();
            let body_handle = self.bodies.insert(body);

            let collider =
                ColliderBuilder::cuboid(to_meters(width * 0.5), to_meters(LEDGE_HALF_THICKNESS_PX))
                    .friction(0.72)
                    .restitution(0.08)
                    .build();
            self.colliders
                .insert_with_parent(collider, body_handle, &mut self.bodies);

            self.ledge_bodies.push(LedgeEntry {
                body_handle,
                ledge_index,
            });
        }
    }

    pub fn find_snap_ledge_with_margin(
        &self,
        x: f32,
        y: f32,
        half_w: f32,
        horiz_margin: f32,
    ) -> Option<(f32, f32, u32)> {
        let mut best: Option<(f32, f32, f32, u32)> = None;
        for ledge in &self.ledges {
            if x < ledge.x1 - horiz_margin || x > ledge.x2 + horiz_margin {
                continue;
            }
            let dy = (y - ledge.y).abs();
            if dy > SNAP_VERTICAL_TOLERANCE_PX {
                continue;
            }
            let min_x = ledge.x1 + half_w;
            let max_x = ledge.x2 - half_w;
            if max_x < min_x {
                continue;
            }
            let snapped_x = x.clamp(min_x, max_x);
            let score = dy + (snapped_x - x).abs() * 0.5;
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, snapped_x, ledge.y, ledge.window_id));
            }
        }

        best.map(|(_, sx, sy, win_id)| (sx, sy, win_id))
    }

    #[allow(dead_code)]
    pub fn find_snap_ledge(&self, x: f32, y: f32, kind: DominoKind) -> Option<(f32, f32, u32)> {
        let half_w = kind.spec().width_px * 0.5;
        self.find_snap_ledge_with_margin(x, y, half_w, SNAP_HORIZONTAL_MARGIN_PX)
    }

    /// Finds an existing Seesaw plank or Ramp surface right under `(x, y)` so dominoes and marbles
    /// can be placed directly onto a seesaw end or at the top of a ramp.
    fn find_snap_gadget_surface(
        &self,
        x: f32,
        y: f32,
        item_half_h: f32,
        allow_ramp: bool,
    ) -> Option<(f32, f32, Option<u32>)> {
        let mut best: Option<(f32, f32, f32, Option<u32>)> = None;
        for entry in &self.items {
            let valid = match entry.kind {
                PlaceableKind::Seesaw => true,
                PlaceableKind::Ramp => allow_ramp,
                _ => false,
            };
            if !valid {
                continue;
            }
            let Some(rb) = self.bodies.get(entry.body_handle) else {
                continue;
            };
            let pos = rb.translation();
            let cx = to_px(pos.x);
            let cy = to_px(pos.y);
            let angle = rb.rotation().angle();
            let (w, h) = entry.kind.dimensions_px();
            let usable_half_w = w * 0.5 - 8.0;

            let dx = x - cx;
            if dx.abs() > usable_half_w {
                continue;
            }
            let surface_y = cy + dx * angle.tan() - (h * 0.5) / angle.cos().max(0.5);
            let dy = (y - surface_y).abs();
            if dy > 42.0 {
                continue;
            }
            let center_y = surface_y - item_half_h - 1.5;
            if best.is_none_or(|b| dy < b.0) {
                best = Some((dy, x, center_y, entry.attached_window_id));
            }
        }
        best.map(|(_, sx, sy, win_id)| (sx, sy, win_id))
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn place_domino(&mut self, x: f32, y: f32, kind: DominoKind) -> bool {
        self.place_item(x, y, kind.into(), 1)
    }

    pub fn place_item(&mut self, x: f32, y: f32, kind: PlaceableKind, direction: i8) -> bool {
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        let dir = normalize_dir(direction);
        let (width_px, height_px) = kind.dimensions_px();

        let (spawn_x, spawn_y, spawn_angle, attached) = match kind {
            PlaceableKind::Classic | PlaceableKind::HeavySteel | PlaceableKind::LightNeon => {
                let (sx, cy, attached) = if let Some(surface) =
                    self.find_snap_gadget_surface(x, y, height_px * 0.5, false)
                {
                    surface
                } else {
                    let Some((sx, ledge_y, win_id)) = self.find_snap_ledge_with_margin(
                        x,
                        y,
                        width_px * 0.5,
                        SNAP_HORIZONTAL_MARGIN_PX,
                    ) else {
                        return false;
                    };
                    (sx, ledge_y - height_px * 0.5 - 0.5, Some(win_id))
                };

                let min_sep_x = width_px * 1.25;
                let overlaps = self.items.iter().any(|entry| {
                    if matches!(
                        entry.kind,
                        PlaceableKind::Seesaw
                            | PlaceableKind::Ramp
                            | PlaceableKind::Spinner
                            | PlaceableKind::Portal
                    ) {
                        return false;
                    }
                    let (ew, eh) = entry.kind.dimensions_px();
                    let sep_x = if entry.kind == PlaceableKind::Trampoline {
                        (ew + width_px) * 0.5
                    } else {
                        min_sep_x
                    };
                    let sep_y = if entry.kind == PlaceableKind::Trampoline {
                        (eh + height_px) * 0.5
                    } else {
                        height_px * 0.65
                    };
                    self.bodies.get(entry.body_handle).is_some_and(|rb| {
                        let pos = rb.translation();
                        let dx = (to_px(pos.x) - sx).abs();
                        let dy = (to_px(pos.y) - cy).abs();
                        dx < sep_x && dy < sep_y
                    })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, 0.0, attached)
            }
            PlaceableKind::Marble => {
                let (sx, cy, attached) = if let Some(surface) =
                    self.find_snap_gadget_surface(x, y, MARBLE_RADIUS_PX, true)
                {
                    surface
                } else {
                    let Some((sx, ledge_y, win_id)) = self.find_snap_ledge_with_margin(
                        x,
                        y,
                        MARBLE_RADIUS_PX,
                        SNAP_HORIZONTAL_MARGIN_PX,
                    ) else {
                        return false;
                    };
                    (sx, ledge_y - MARBLE_RADIUS_PX - 0.5, Some(win_id))
                };

                let overlaps = self.items.iter().any(|entry| {
                    if matches!(
                        entry.kind,
                        PlaceableKind::Seesaw
                            | PlaceableKind::Ramp
                            | PlaceableKind::Spinner
                            | PlaceableKind::Portal
                    ) {
                        return false;
                    }
                    self.bodies.get(entry.body_handle).is_some_and(|rb| {
                        let pos = rb.translation();
                        if entry.kind == PlaceableKind::Trampoline {
                            let (ew, eh) = entry.kind.dimensions_px();
                            (to_px(pos.x) - sx).abs() < ew * 0.5 + MARBLE_RADIUS_PX
                                && (to_px(pos.y) - cy).abs() < eh * 0.5 + MARBLE_RADIUS_PX
                        } else {
                            let dx = to_px(pos.x) - sx;
                            let dy = to_px(pos.y) - cy;
                            (dx * dx + dy * dy).sqrt() < MARBLE_RADIUS_PX * 1.65
                        }
                    })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, 0.0, attached)
            }
            PlaceableKind::Ramp => {
                let angle = (dir as f32) * RAMP_TILT_RAD;
                let bottom_offset = ramp_bottom_offset_px();
                // Snap to a ledge only when the pointer is directly over the ledge surface;
                // otherwise place freely so ramps can bridge gaps between windows cleanly.
                let mut best_ledge: Option<(f32, f32, u32)> = None;
                for ledge in &self.ledges {
                    if x < ledge.x1 + 10.0 || x > ledge.x2 - 10.0 {
                        continue;
                    }
                    let dy = (y - ledge.y).abs();
                    if dy <= 38.0 && best_ledge.is_none_or(|b| dy < b.0) {
                        best_ledge = Some((dy, ledge.y, ledge.window_id));
                    }
                }
                let (sx, cy, attached) = if let Some((_, ledge_y, win_id)) = best_ledge {
                    (x, ledge_y - bottom_offset, Some(win_id))
                } else {
                    (x, y, None)
                };

                let overlaps = self.items.iter().any(|entry| {
                    entry.kind == PlaceableKind::Ramp
                        && self.bodies.get(entry.body_handle).is_some_and(|rb| {
                            let pos = rb.translation();
                            (to_px(pos.x) - sx).abs() < 44.0 && (to_px(pos.y) - cy).abs() < 24.0
                        })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, angle, attached)
            }
            PlaceableKind::Trampoline => {
                let Some((sx, ledge_y, win_id)) =
                    self.find_snap_ledge_with_margin(x, y, 22.0, SNAP_HORIZONTAL_MARGIN_PX + 12.0)
                else {
                    return false;
                };
                let cy = ledge_y - height_px * 0.5 - 0.5;
                let overlaps = self.items.iter().any(|entry| {
                    entry.kind == PlaceableKind::Trampoline
                        && self.bodies.get(entry.body_handle).is_some_and(|rb| {
                            let pos = rb.translation();
                            (to_px(pos.x) - sx).abs() < 52.0 && (to_px(pos.y) - cy).abs() < 20.0
                        })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, 0.0, Some(win_id))
            }
            PlaceableKind::Seesaw => {
                let Some((sx, ledge_y, win_id)) =
                    self.find_snap_ledge_with_margin(x, y, 36.0, SNAP_HORIZONTAL_MARGIN_PX + 16.0)
                else {
                    return false;
                };
                let cy = ledge_y - SEESAW_FULCRUM_HEIGHT_PX;
                let overlaps = self.items.iter().any(|entry| {
                    entry.kind == PlaceableKind::Seesaw
                        && self.bodies.get(entry.body_handle).is_some_and(|rb| {
                            let pos = rb.translation();
                            (to_px(pos.x) - sx).abs() < 84.0 && (to_px(pos.y) - cy).abs() < 28.0
                        })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, 0.0, Some(win_id))
            }
            PlaceableKind::Spinner => {
                // Allow mid-air placement or light snapping above a ledge so spinners can catch falling items
                let mut best_ledge: Option<(f32, f32, u32)> = None;
                for ledge in &self.ledges {
                    if x < ledge.x1 + 12.0 || x > ledge.x2 - 12.0 {
                        continue;
                    }
                    let dy = (y - (ledge.y - height_px * 0.5 - 6.0)).abs();
                    if dy <= 28.0 && best_ledge.is_none_or(|b| dy < b.0) {
                        best_ledge = Some((dy, ledge.y, ledge.window_id));
                    }
                }
                let (sx, cy, attached) = if let Some((_, ledge_y, win_id)) = best_ledge {
                    (x, ledge_y - height_px * 0.5 - 6.0, Some(win_id))
                } else {
                    (x, y, None)
                };
                let overlaps = self.items.iter().any(|entry| {
                    entry.kind == PlaceableKind::Spinner
                        && self.bodies.get(entry.body_handle).is_some_and(|rb| {
                            let pos = rb.translation();
                            (to_px(pos.x) - sx).abs() < 56.0 && (to_px(pos.y) - cy).abs() < 56.0
                        })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, 0.0, attached)
            }
            PlaceableKind::Portal => {
                // Free mid-air placement or light ledge snap so entry/exit portals can span any windows
                let mut best_ledge: Option<(f32, f32, u32)> = None;
                for ledge in &self.ledges {
                    if x < ledge.x1 + 12.0 || x > ledge.x2 - 12.0 {
                        continue;
                    }
                    let dy = (y - ledge.y).abs();
                    if dy <= 34.0 && best_ledge.is_none_or(|b| dy < b.0) {
                        best_ledge = Some((dy, ledge.y, ledge.window_id));
                    }
                }
                let (sx, cy, attached) = if let Some((_, ledge_y, win_id)) = best_ledge {
                    (x, ledge_y - height_px * 0.5 - 4.0, Some(win_id))
                } else {
                    (x, y, None)
                };
                let overlaps = self.items.iter().any(|entry| {
                    entry.kind == PlaceableKind::Portal
                        && self.bodies.get(entry.body_handle).is_some_and(|rb| {
                            let pos = rb.translation();
                            (to_px(pos.x) - sx).abs() < 34.0 && (to_px(pos.y) - cy).abs() < 40.0
                        })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, 0.0, attached)
            }
            PlaceableKind::GoalBell => {
                let Some((sx, ledge_y, win_id)) =
                    self.find_snap_ledge_with_margin(x, y, 17.0, SNAP_HORIZONTAL_MARGIN_PX + 10.0)
                else {
                    return false;
                };
                let cy = ledge_y - height_px * 0.5 - 0.5;
                let overlaps = self.items.iter().any(|entry| {
                    entry.kind == PlaceableKind::GoalBell
                        && self.bodies.get(entry.body_handle).is_some_and(|rb| {
                            let pos = rb.translation();
                            (to_px(pos.x) - sx).abs() < 34.0 && (to_px(pos.y) - cy).abs() < 40.0
                        })
                });
                if overlaps {
                    return false;
                }
                (sx, cy, 0.0, Some(win_id))
            }
        };

        self.spawn_item_body(spawn_x, spawn_y, spawn_angle, kind, dir, attached);

        if !self.simulation_started {
            self.snapshot.push(ItemBlueprint {
                x: spawn_x,
                y: spawn_y,
                angle: spawn_angle,
                kind,
                direction: dir,
                attached_window_id: attached,
            });
        }
        true
    }

    fn spawn_item_body(
        &mut self,
        center_x: f32,
        center_y: f32,
        angle: f32,
        kind: PlaceableKind,
        direction: i8,
        attached_window_id: Option<u32>,
    ) -> u64 {
        let dir = normalize_dir(direction);
        let id = self.next_item_id;
        self.next_item_id += 1;

        let (body_handle, collider_handle, anchor_handle, joint_handle) = match kind {
            PlaceableKind::Classic | PlaceableKind::HeavySteel | PlaceableKind::LightNeon => {
                let spec = kind.as_domino().expect("domino kind").spec();
                let body = RigidBodyBuilder::dynamic()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .ccd_enabled(true)
                    .linear_damping(0.08)
                    .angular_damping(0.12)
                    .build();
                let body_handle = self.bodies.insert(body);

                let collider = ColliderBuilder::cuboid(
                    to_meters(spec.width_px * 0.5),
                    to_meters(spec.height_px * 0.5),
                )
                .density(spec.density)
                .friction(spec.friction)
                .restitution(spec.restitution)
                .active_events(ActiveEvents::CONTACT_FORCE_EVENTS | ActiveEvents::COLLISION_EVENTS)
                .contact_force_event_threshold(0.05)
                .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(collider, body_handle, &mut self.bodies);
                (body_handle, collider_handle, None, None)
            }
            PlaceableKind::Marble => {
                let body = RigidBodyBuilder::dynamic()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .ccd_enabled(true)
                    .linear_damping(0.02)
                    .angular_damping(0.03)
                    .build();
                let body_handle = self.bodies.insert(body);

                let collider = ColliderBuilder::ball(to_meters(MARBLE_RADIUS_PX))
                    .density(2.0)
                    .friction(0.08)
                    .restitution(0.35)
                    .active_events(
                        ActiveEvents::CONTACT_FORCE_EVENTS | ActiveEvents::COLLISION_EVENTS,
                    )
                    .contact_force_event_threshold(0.04)
                    .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(collider, body_handle, &mut self.bodies);
                (body_handle, collider_handle, None, None)
            }
            PlaceableKind::Ramp => {
                let (w, h) = kind.dimensions_px();
                let body = RigidBodyBuilder::fixed()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .build();
                let body_handle = self.bodies.insert(body);

                let collider = ColliderBuilder::cuboid(to_meters(w * 0.5), to_meters(h * 0.5))
                    .friction(0.03)
                    .restitution(0.15)
                    .active_events(ActiveEvents::CONTACT_FORCE_EVENTS)
                    .contact_force_event_threshold(0.05)
                    .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(collider, body_handle, &mut self.bodies);
                (body_handle, collider_handle, None, None)
            }
            PlaceableKind::Trampoline => {
                let (w, h) = kind.dimensions_px();
                let body = RigidBodyBuilder::fixed()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .build();
                let body_handle = self.bodies.insert(body);

                let collider = ColliderBuilder::cuboid(to_meters(w * 0.5), to_meters(h * 0.5))
                    .friction(0.35)
                    .restitution(0.92)
                    .active_events(
                        ActiveEvents::CONTACT_FORCE_EVENTS | ActiveEvents::COLLISION_EVENTS,
                    )
                    .contact_force_event_threshold(0.02)
                    .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(collider, body_handle, &mut self.bodies);
                (body_handle, collider_handle, None, None)
            }
            PlaceableKind::Seesaw => {
                let (w, h) = kind.dimensions_px();
                let anchor_body = RigidBodyBuilder::fixed()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .build();
                let anchor_handle = self.bodies.insert(anchor_body);

                let plank_body = RigidBodyBuilder::dynamic()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .ccd_enabled(true)
                    .linear_damping(0.04)
                    .angular_damping(0.14)
                    .build();
                let body_handle = self.bodies.insert(plank_body);

                let collider = ColliderBuilder::cuboid(to_meters(w * 0.5), to_meters(h * 0.5))
                    .density(1.8)
                    .friction(0.6)
                    .restitution(0.22)
                    .active_events(ActiveEvents::CONTACT_FORCE_EVENTS)
                    .contact_force_event_threshold(0.05)
                    .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(collider, body_handle, &mut self.bodies);

                // Small end-stop lips keep marbles seated on a tilted seesaw until lever launch
                for side in [-1.0_f32, 1.0_f32] {
                    let lip = ColliderBuilder::cuboid(to_meters(2.5), to_meters(4.0))
                        .translation(vector![
                            to_meters(side * (w * 0.5 - 2.5)),
                            to_meters(-(h * 0.5 + 3.5))
                        ])
                        .density(0.4)
                        .friction(0.5)
                        .restitution(0.1)
                        .build();
                    self.colliders
                        .insert_with_parent(lip, body_handle, &mut self.bodies);
                }

                let joint = RevoluteJointBuilder::new()
                    .local_anchor1(point![0.0, 0.0])
                    .local_anchor2(point![0.0, 0.0])
                    .limits([-SEESAW_MAX_ANGLE_RAD, SEESAW_MAX_ANGLE_RAD])
                    .build();
                let joint_handle =
                    self.impulse_joints
                        .insert(anchor_handle, body_handle, joint, true);

                (
                    body_handle,
                    collider_handle,
                    Some(anchor_handle),
                    Some(joint_handle),
                )
            }
            PlaceableKind::Spinner => {
                let (w, _) = kind.dimensions_px();
                let anchor_body = RigidBodyBuilder::fixed()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .build();
                let anchor_handle = self.bodies.insert(anchor_body);

                let wheel_body = RigidBodyBuilder::dynamic()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .ccd_enabled(true)
                    .angular_damping(0.22)
                    .build();
                let body_handle = self.bodies.insert(wheel_body);

                let blade_a = ColliderBuilder::cuboid(to_meters(w * 0.5), to_meters(4.0))
                    .density(1.2)
                    .friction(0.35)
                    .restitution(0.35)
                    .active_events(ActiveEvents::CONTACT_FORCE_EVENTS)
                    .contact_force_event_threshold(0.05)
                    .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(blade_a, body_handle, &mut self.bodies);

                let blade_b = ColliderBuilder::cuboid(to_meters(4.0), to_meters(w * 0.5))
                    .density(1.2)
                    .friction(0.35)
                    .restitution(0.35)
                    .active_events(ActiveEvents::CONTACT_FORCE_EVENTS)
                    .contact_force_event_threshold(0.05)
                    .build();
                self.colliders
                    .insert_with_parent(blade_b, body_handle, &mut self.bodies);

                let joint = RevoluteJointBuilder::new()
                    .local_anchor1(point![0.0, 0.0])
                    .local_anchor2(point![0.0, 0.0])
                    .build();
                let joint_handle =
                    self.impulse_joints
                        .insert(anchor_handle, body_handle, joint, true);

                (
                    body_handle,
                    collider_handle,
                    Some(anchor_handle),
                    Some(joint_handle),
                )
            }
            PlaceableKind::Portal => {
                let (w, h) = kind.dimensions_px();
                let body = RigidBodyBuilder::fixed()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .build();
                let body_handle = self.bodies.insert(body);

                let collider = ColliderBuilder::cuboid(to_meters(w * 0.42), to_meters(h * 0.44))
                    .sensor(true)
                    .active_events(ActiveEvents::COLLISION_EVENTS)
                    .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(collider, body_handle, &mut self.bodies);
                (body_handle, collider_handle, None, None)
            }
            PlaceableKind::GoalBell => {
                let (w, h) = kind.dimensions_px();
                let body = RigidBodyBuilder::fixed()
                    .translation(vector![to_meters(center_x), to_meters(center_y)])
                    .rotation(angle)
                    .build();
                let body_handle = self.bodies.insert(body);

                let collider = ColliderBuilder::cuboid(to_meters(w * 0.46), to_meters(h * 0.48))
                    .friction(0.4)
                    .restitution(0.45)
                    .active_events(
                        ActiveEvents::COLLISION_EVENTS | ActiveEvents::CONTACT_FORCE_EVENTS,
                    )
                    .contact_force_event_threshold(0.03)
                    .build();
                let collider_handle =
                    self.colliders
                        .insert_with_parent(collider, body_handle, &mut self.bodies);
                (body_handle, collider_handle, None, None)
            }
        };

        self.items.push(ItemEntry {
            id,
            kind,
            direction: dir,
            body_handle,
            collider_handle,
            anchor_handle,
            joint_handle,
            attached_window_id,
            bounce: 0.0,
        });
        id
    }

    pub fn push_at(&mut self, x: f32, y: f32, dir_x: f32) -> bool {
        if !x.is_finite() || !y.is_finite() || !dir_x.is_finite() {
            return false;
        }
        let mut closest_knockable: Option<(f32, usize)> = None;
        let mut closest_seesaw: Option<(f32, usize)> = None;

        for (idx, entry) in self.items.iter().enumerate() {
            let Some(rb) = self.bodies.get(entry.body_handle) else {
                continue;
            };
            let pos = rb.translation();
            let dx = to_px(pos.x) - x;
            let dy = to_px(pos.y) - y;
            let dist = (dx * dx + dy * dy).sqrt();

            if entry.kind.is_knockable() {
                if dist <= 64.0 && closest_knockable.is_none_or(|c| dist < c.0) {
                    closest_knockable = Some((dist, idx));
                }
            } else if entry.kind == PlaceableKind::Seesaw
                && dist <= 74.0
                && closest_seesaw.is_none_or(|c| dist < c.0)
            {
                closest_seesaw = Some((dist, idx));
            }
        }

        let direction = if dir_x >= 0.0 { 1.0 } else { -1.0 };
        if let Some((_, idx)) = closest_knockable {
            self.apply_push_to_index(idx, direction);
            return true;
        }
        if let Some((_, idx)) = closest_seesaw {
            if !self.simulation_started {
                self.capture_current_snapshot();
                self.simulation_started = true;
            }
            let handle = self.items[idx].body_handle;
            if let Some(rb) = self.bodies.get_mut(handle) {
                let pos = *rb.translation();
                let side = if x < to_px(pos.x) { -1.0 } else { 1.0 };
                rb.apply_impulse_at_point(
                    vector![0.0, 2.2],
                    point![pos.x + side * to_meters(50.0), pos.y],
                    true,
                );
            }
            return true;
        }

        false
    }

    pub fn knock_first(&mut self) -> bool {
        let best_idx = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(idx, entry)| {
                if !entry.kind.is_knockable() {
                    return None;
                }
                let rb = self.bodies.get(entry.body_handle)?;
                if entry.kind.as_domino().is_some() && rb.rotation().angle().abs() > 0.6 {
                    return None;
                }
                let pos = rb.translation();
                let score = (to_px(pos.y) * 0.6) + to_px(pos.x);
                Some((score, idx))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, idx)| idx)
            .or_else(|| self.items.iter().position(|e| e.kind.is_knockable()));

        let Some(idx) = best_idx else {
            return false;
        };
        let direction = if self.items[idx].kind == PlaceableKind::Marble {
            self.items[idx].direction as f32
        } else {
            1.0
        };
        self.apply_push_to_index(idx, direction);
        true
    }

    fn apply_push_to_index(&mut self, idx: usize, direction: f32) {
        if !self.simulation_started {
            self.capture_current_snapshot();
            self.simulation_started = true;
        }

        let entry = &self.items[idx];
        let kind = entry.kind;
        let handle = entry.body_handle;

        if let Some(rb) = self.bodies.get_mut(handle) {
            if let Some(domino) = kind.as_domino() {
                let spec = domino.spec();
                let pos = *rb.translation();
                let top_y = pos.y - to_meters(spec.height_px * 0.42);
                rb.apply_impulse_at_point(
                    vector![direction * spec.push_impulse, 0.0],
                    point![pos.x, top_y],
                    true,
                );
            } else if kind == PlaceableKind::Marble {
                rb.apply_impulse(vector![direction * MARBLE_PUSH_IMPULSE, 0.0], true);
            }
        }
    }

    fn capture_current_snapshot(&mut self) {
        let mut blueprints = Vec::with_capacity(self.items.len());
        for entry in &self.items {
            if let Some(rb) = self.bodies.get(entry.body_handle) {
                let pos = rb.translation();
                blueprints.push(ItemBlueprint {
                    x: to_px(pos.x),
                    y: to_px(pos.y),
                    angle: rb.rotation().angle(),
                    kind: entry.kind,
                    direction: entry.direction,
                    attached_window_id: entry.attached_window_id,
                });
            }
        }
        self.snapshot = blueprints;
    }

    pub fn replay(&mut self) -> bool {
        if self.snapshot.is_empty() {
            return false;
        }
        let blueprints = self.snapshot.clone();
        self.remove_all_item_bodies();
        for bp in &blueprints {
            self.spawn_item_body(
                bp.x,
                bp.y,
                bp.angle,
                bp.kind,
                bp.direction,
                bp.attached_window_id,
            );
        }
        self.trampoline_cooldowns.clear();
        self.portal_cooldowns.clear();
        self.highlight_slowmo_remaining = 0.0;
        self.goal_reached = false;
        self.chain_elapsed_secs = 0.0;
        self.simulation_started = false;
        true
    }

    /// Automatically lays out a multi-window domino & gadget course across visible ledges.
    pub fn auto_fill_ledges(&mut self, preferred_kind: PlaceableKind) -> usize {
        let domino_kind = preferred_kind.as_domino().unwrap_or(DominoKind::Classic);
        let domino_placeable: PlaceableKind = domino_kind.into();
        let domino_spec = domino_kind.spec();

        let mut window_ledges: Vec<Ledge> = self
            .ledges
            .iter()
            .copied()
            .filter(|l| !l.is_screen_floor && l.width() >= 96.0)
            .collect();

        if window_ledges.is_empty() {
            if let Some(floor) = self.ledges.iter().find(|l| l.is_screen_floor) {
                let usable = (floor.width() * 0.65).clamp(240.0, 960.0);
                let cx = (floor.x1 + floor.x2) * 0.5;
                window_ledges.push(Ledge {
                    x1: cx - usable * 0.5,
                    x2: cx + usable * 0.5,
                    ..*floor
                });
            }
        }

        if window_ledges.is_empty() {
            return 0;
        }

        window_ledges.sort_by(|a, b| a.y.total_cmp(&b.y).then_with(|| a.x1.total_cmp(&b.x1)));
        window_ledges.truncate(6);

        self.clear_all();

        let spacing = domino_spec.auto_spacing_px.max(22.0);
        let last_idx = window_ledges.len() - 1;

        for (idx, cur) in window_ledges.iter().enumerate() {
            let next_lower = window_ledges[idx + 1..]
                .iter()
                .find(|n| n.y > cur.y + 20.0 && n.y - cur.y <= 320.0);

            let dir: i8 = if let Some(next) = next_lower {
                let cur_mid = (cur.x1 + cur.x2) * 0.5;
                let next_mid = (next.x1 + next.x2) * 0.5;
                if next_mid >= cur_mid {
                    1
                } else {
                    -1
                }
            } else {
                1
            };

            let margin_left = 20.0;
            let margin_right = 20.0;
            let mut start_x = cur.x1 + margin_left;
            let mut end_x = cur.x2 - margin_right;

            let mut place_marble_at: Option<(f32, i8)> = None;
            let mut place_goal_at: Option<f32> = None;

            if idx == last_idx && end_x - start_x >= 96.0 {
                if dir > 0 {
                    place_goal_at = Some(end_x - 10.0);
                    end_x -= 40.0;
                } else {
                    place_goal_at = Some(start_x + 10.0);
                    start_x += 40.0;
                }
            } else if let Some(next) = next_lower {
                let drop_edge_x = if dir > 0 { cur.x2 } else { cur.x1 };
                let horiz_gap = if dir > 0 {
                    next.x1 - cur.x2
                } else {
                    cur.x1 - next.x2
                };
                if horiz_gap <= 210.0 && end_x - start_x >= 84.0 {
                    if dir > 0 {
                        place_marble_at = Some((cur.x2 - 16.0, 1));
                        end_x = (cur.x2 - 42.0).max(start_x);
                    } else {
                        place_marble_at = Some((cur.x1 + 16.0, -1));
                        start_x = (cur.x1 + 42.0).min(end_x);
                    }

                    // Bridge medium horizontal gaps with a downward ramp
                    if horiz_gap > 36.0 && horiz_gap <= 155.0 {
                        let dy = next.y - cur.y;
                        if (24.0..=150.0).contains(&dy) {
                            let bridge_x = drop_edge_x + (dir as f32) * (horiz_gap * 0.5 + 8.0);
                            let bridge_y = cur.y + dy * 0.48;
                            self.place_item(bridge_x, bridge_y, PlaceableKind::Ramp, dir);
                        }
                    }
                }
            }

            if end_x >= start_x {
                let mut x = start_x;
                let mut placed_on_ledge = 0usize;
                while x <= end_x && placed_on_ledge < 28 {
                    if self.place_item(x, cur.y - 2.0, domino_placeable, dir) {
                        placed_on_ledge += 1;
                    }
                    x += spacing;
                }
            }

            if let Some((mx, mdir)) = place_marble_at {
                self.place_item(mx, cur.y - 2.0, PlaceableKind::Marble, mdir);
            }
            if let Some(gx) = place_goal_at {
                self.place_item(gx, cur.y - 2.0, PlaceableKind::GoalBell, 1);
            }
        }

        self.capture_current_snapshot();
        self.items.len()
    }

    pub fn export_course(&self, display: DisplayBounds) -> Result<CourseDocument, String> {
        if !display.width.is_finite()
            || !display.height.is_finite()
            || display.width <= 1.0
            || display.height <= 1.0
        {
            return Err("Invalid display bounds".to_string());
        }

        let blueprints: Vec<ItemBlueprint> = if !self.snapshot.is_empty() {
            self.snapshot.clone()
        } else {
            self.items
                .iter()
                .filter_map(|entry| {
                    let rb = self.bodies.get(entry.body_handle)?;
                    let pos = rb.translation();
                    Some(ItemBlueprint {
                        x: to_px(pos.x),
                        y: to_px(pos.y),
                        angle: rb.rotation().angle(),
                        kind: entry.kind,
                        direction: entry.direction,
                        attached_window_id: entry.attached_window_id,
                    })
                })
                .collect()
        };

        if blueprints.is_empty() {
            return Err("No items to export".to_string());
        }

        let items = blueprints
            .into_iter()
            .take(MAX_COURSE_ITEMS)
            .map(|bp| CourseItem {
                x_norm: ((bp.x - display.x) / display.width).clamp(0.0, 1.0),
                y_norm: ((bp.y - display.y) / display.height).clamp(0.0, 1.0),
                angle: bp.angle,
                kind: bp.kind,
                direction: bp.direction,
            })
            .collect();

        Ok(CourseDocument {
            version: COURSE_SCHEMA_VERSION,
            gravity: self.gravity_preset,
            items,
        })
    }

    pub fn import_course(
        &mut self,
        doc: CourseDocument,
        display: DisplayBounds,
    ) -> Result<usize, String> {
        if doc.version != COURSE_SCHEMA_VERSION {
            return Err(format!(
                "Unsupported course schema version: {}",
                doc.version
            ));
        }
        if doc.items.is_empty() {
            return Err("Course contains no items".to_string());
        }
        if doc.items.len() > MAX_COURSE_ITEMS {
            return Err(format!(
                "Course exceeds maximum item count ({MAX_COURSE_ITEMS})"
            ));
        }
        if !display.width.is_finite()
            || !display.height.is_finite()
            || display.width <= 1.0
            || display.height <= 1.0
        {
            return Err("Invalid display bounds".to_string());
        }

        for item in &doc.items {
            if !item.x_norm.is_finite() || !item.y_norm.is_finite() || !item.angle.is_finite() {
                return Err("Course contains non-finite coordinates".to_string());
            }
        }

        self.clear_all();
        self.gravity_preset = doc.gravity;

        for item in &doc.items {
            let px = display.x + item.x_norm.clamp(0.0, 1.0) * display.width;
            let py = display.y + item.y_norm.clamp(0.0, 1.0) * display.height;
            let dir = normalize_dir(item.direction);
            let (_, h) = item.kind.dimensions_px();

            // Re-attach to a nearby ledge if one sits right underneath the imported item
            let bottom_y = py + h * 0.5;
            let attached = self
                .find_snap_ledge_with_margin(px, bottom_y, 8.0, 16.0)
                .filter(|&(_, ly, _)| (ly - bottom_y).abs() <= 24.0)
                .map(|(_, _, win_id)| win_id);

            self.spawn_item_body(px, py, item.angle, item.kind, dir, attached);
        }

        self.capture_current_snapshot();
        Ok(self.items.len())
    }

    pub fn erase_at(&mut self, x: f32, y: f32, radius_px: f32) -> usize {
        if !x.is_finite() || !y.is_finite() || !radius_px.is_finite() {
            return 0;
        }
        let existing = std::mem::take(&mut self.items);
        let mut kept = Vec::with_capacity(existing.len());
        let mut removed = 0;

        for entry in existing {
            let should_remove = self.bodies.get(entry.body_handle).is_some_and(|rb| {
                let pos = rb.translation();
                let dx = x - to_px(pos.x);
                let dy = y - to_px(pos.y);
                let angle = rb.rotation().angle();
                let (w, h) = entry.kind.dimensions_px();

                let cos_a = angle.cos();
                let sin_a = angle.sin();
                let lx = dx * cos_a + dy * sin_a;
                let ly = -dx * sin_a + dy * cos_a;

                let hit_x = w * 0.5 + radius_px * 0.65;
                let hit_y = h * 0.5 + radius_px * 0.65;
                lx.abs() <= hit_x && ly.abs() <= hit_y
            });

            if should_remove {
                self.remove_entry_bodies(&entry);
                removed += 1;
            } else {
                kept.push(entry);
            }
        }

        self.items = kept;
        if self.items.is_empty() {
            self.snapshot.clear();
            self.trampoline_cooldowns.clear();
            self.portal_cooldowns.clear();
            self.highlight_slowmo_remaining = 0.0;
            self.goal_reached = false;
            self.chain_elapsed_secs = 0.0;
            self.simulation_started = false;
        } else if removed > 0 && !self.simulation_started {
            self.capture_current_snapshot();
        }
        removed
    }

    pub fn clear_all(&mut self) {
        self.remove_all_item_bodies();
        self.snapshot.clear();
        self.trampoline_cooldowns.clear();
        self.portal_cooldowns.clear();
        self.highlight_slowmo_remaining = 0.0;
        self.goal_reached = false;
        self.chain_elapsed_secs = 0.0;
        self.simulation_started = false;
    }

    fn remove_entry_bodies(&mut self, entry: &ItemEntry) {
        self.bodies.remove(
            entry.body_handle,
            &mut self.island_manager,
            &mut self.colliders,
            &mut self.impulse_joints,
            &mut self.multibody_joints,
            true,
        );
        if let Some(anchor) = entry.anchor_handle {
            self.bodies.remove(
                anchor,
                &mut self.island_manager,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody_joints,
                true,
            );
        }
    }

    fn remove_all_item_bodies(&mut self) {
        let drained = std::mem::take(&mut self.items);
        for entry in &drained {
            self.remove_entry_bodies(entry);
        }
    }

    pub fn step(&mut self, dt_seconds: f32) -> Vec<ClackEvent> {
        if self.items.is_empty() {
            return Vec::new();
        }

        if self.highlight_slowmo_remaining > 0.0 {
            self.highlight_slowmo_remaining =
                (self.highlight_slowmo_remaining - dt_seconds).max(0.0);
        }

        let slowmo_mult = if self.highlight_slowmo_remaining > 0.0
            && self.gravity_preset != GravityPreset::SlowMo
        {
            AUTO_SLOWMO_TIME_SCALE
        } else {
            1.0
        };
        let scaled_dt = (dt_seconds * self.gravity_preset.time_scale() * slowmo_mult)
            .clamp(1.0 / 240.0, 1.0 / 30.0);
        self.integration_parameters.dt = scaled_dt;

        for entry in &mut self.items {
            if entry.bounce > 0.0 {
                entry.bounce = (entry.bounce - scaled_dt * 4.5).max(0.0);
            }
        }
        self.trampoline_cooldowns.retain(|_, remaining| {
            *remaining -= scaled_dt;
            *remaining > 0.0
        });
        self.portal_cooldowns.retain(|_, remaining| {
            *remaining -= scaled_dt;
            *remaining > 0.0
        });

        let gravity = vector![0.0, self.gravity_preset.gravity_y()];
        let collector = ContactCollector::default();

        self.pipeline.step(
            &gravity,
            &self.integration_parameters,
            &mut self.island_manager,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.impulse_joints,
            &mut self.multibody_joints,
            &mut self.ccd_solver,
            None,
            &(),
            &collector,
        );

        let mut clacks = Vec::new();

        let started_contacts = collector.drain_started();
        let mut bounce_pairs: HashSet<(usize, usize)> = HashSet::new();
        let mut portal_hits: HashSet<(usize, usize)> = HashSet::new();
        let mut goal_hits: HashSet<usize> = HashSet::new();

        let collider_to_idx: HashMap<ColliderHandle, usize> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, e)| (e.collider_handle, i))
            .collect();

        for (c1, c2) in started_contacts {
            let (Some(&i1), Some(&i2)) = (collider_to_idx.get(&c1), collider_to_idx.get(&c2))
            else {
                continue;
            };
            if self.items[i1].kind == PlaceableKind::Trampoline
                && self.items[i2].kind.is_knockable()
            {
                bounce_pairs.insert((i1, i2));
            } else if self.items[i2].kind == PlaceableKind::Trampoline
                && self.items[i1].kind.is_knockable()
            {
                bounce_pairs.insert((i2, i1));
            } else if self.items[i1].kind == PlaceableKind::Portal
                && self.items[i2].kind.is_knockable()
            {
                portal_hits.insert((i1, i2));
            } else if self.items[i2].kind == PlaceableKind::Portal
                && self.items[i1].kind.is_knockable()
            {
                portal_hits.insert((i2, i1));
            } else if self.items[i1].kind == PlaceableKind::GoalBell
                && self.items[i2].kind.is_knockable()
            {
                goal_hits.insert(i1);
            } else if self.items[i2].kind == PlaceableKind::GoalBell
                && self.items[i1].kind.is_knockable()
            {
                goal_hits.insert(i2);
            }
        }

        for (t_idx, tramp) in self.items.iter().enumerate() {
            if tramp.kind != PlaceableKind::Trampoline {
                continue;
            }
            for (o_idx, other) in self.items.iter().enumerate() {
                if !other.kind.is_knockable() {
                    continue;
                }
                if let Some(pair) = self
                    .narrow_phase
                    .contact_pair(tramp.collider_handle, other.collider_handle)
                {
                    if pair.has_any_active_contact {
                        bounce_pairs.insert((t_idx, o_idx));
                    }
                }
            }
        }

        for (t_idx, o_idx) in bounce_pairs {
            let tramp_id = self.items[t_idx].id;
            let other_id = self.items[o_idx].id;
            if self
                .trampoline_cooldowns
                .contains_key(&(tramp_id, other_id))
            {
                continue;
            }

            let tramp_dir = self.items[t_idx].direction as f32;
            let tramp_pos = match self.bodies.get(self.items[t_idx].body_handle) {
                Some(rb) => *rb.translation(),
                None => continue,
            };
            let other_handle = self.items[o_idx].body_handle;
            let other_kind = self.items[o_idx].kind;

            let launched = if let Some(rb) = self.bodies.get_mut(other_handle) {
                let other_pos = *rb.translation();
                if other_pos.y <= tramp_pos.y + to_meters(14.0) {
                    let cur_vx = rb.linvel().x;
                    let launch_vx = if cur_vx * tramp_dir > TRAMPOLINE_LAUNCH_VX_MPS {
                        cur_vx
                    } else {
                        tramp_dir * TRAMPOLINE_LAUNCH_VX_MPS
                    };
                    rb.set_linvel(vector![launch_vx, TRAMPOLINE_LAUNCH_VY_MPS], true);
                    if other_kind.as_domino().is_some() {
                        rb.set_angvel(tramp_dir * 3.2, true);
                    }
                    true
                } else {
                    false
                }
            } else {
                false
            };

            if launched {
                self.items[t_idx].bounce = 1.0;
                self.trampoline_cooldowns
                    .insert((tramp_id, other_id), TRAMPOLINE_COOLDOWN_SECS);
                self.trigger_highlight_slowmo();
                if clacks.len() < MAX_CLACKS_PER_FRAME {
                    clacks.push(ClackEvent {
                        x: to_px(tramp_pos.x),
                        y: to_px(tramp_pos.y),
                        intensity: 0.92,
                        kind: PlaceableKind::Trampoline,
                    });
                }
            }
        }

        // Also detect ongoing sensor overlap with Portals & active contacts with GoalBells
        for (p_idx, item) in self.items.iter().enumerate() {
            if item.kind == PlaceableKind::Portal {
                for (o_idx, other) in self.items.iter().enumerate() {
                    if !other.kind.is_knockable() {
                        continue;
                    }
                    if self
                        .narrow_phase
                        .intersection_pair(item.collider_handle, other.collider_handle)
                        == Some(true)
                    {
                        portal_hits.insert((p_idx, o_idx));
                    }
                }
            } else if item.kind == PlaceableKind::GoalBell {
                for other in &self.items {
                    if !other.kind.is_knockable() {
                        continue;
                    }
                    if let Some(pair) = self
                        .narrow_phase
                        .contact_pair(item.collider_handle, other.collider_handle)
                    {
                        if pair.has_any_active_contact {
                            goal_hits.insert(p_idx);
                        }
                    }
                }
            }
        }

        // Portal pair teleportation: sequential pairing (0 <-> 1, 2 <-> 3, ...)
        let portal_indices: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(idx, e)| (e.kind == PlaceableKind::Portal).then_some(idx))
            .collect();
        let mut portal_partner: HashMap<usize, usize> = HashMap::new();
        for &[a, b] in portal_indices.as_chunks::<2>().0 {
            portal_partner.insert(a, b);
            portal_partner.insert(b, a);
        }

        for (p_idx, o_idx) in portal_hits {
            let Some(&partner_idx) = portal_partner.get(&p_idx) else {
                continue;
            };
            let entry_id = self.items[p_idx].id;
            let partner_id = self.items[partner_idx].id;
            let other_id = self.items[o_idx].id;
            if self.portal_cooldowns.contains_key(&(entry_id, other_id))
                || self.portal_cooldowns.contains_key(&(partner_id, other_id))
            {
                continue;
            }
            let Some(partner_pos) = self
                .bodies
                .get(self.items[partner_idx].body_handle)
                .map(|rb| *rb.translation())
            else {
                continue;
            };
            let partner_dir = self.items[partner_idx].direction as f32;
            let other_handle = self.items[o_idx].body_handle;

            let teleported = if let Some(rb) = self.bodies.get_mut(other_handle) {
                let speed = rb.linvel().norm().max(PORTAL_MIN_EXIT_SPEED_MPS);
                let exit_x = partner_pos.x + to_meters(partner_dir * PORTAL_EXIT_OFFSET_PX);
                let exit_y = partner_pos.y - to_meters(4.0);
                rb.set_translation(vector![exit_x, exit_y], true);
                rb.set_linvel(vector![partner_dir * speed, -0.8], true);
                rb.wake_up(true);
                true
            } else {
                false
            };

            if teleported {
                self.items[p_idx].bounce = 1.0;
                self.items[partner_idx].bounce = 1.0;
                self.portal_cooldowns
                    .insert((entry_id, other_id), PORTAL_COOLDOWN_SECS);
                self.portal_cooldowns
                    .insert((partner_id, other_id), PORTAL_COOLDOWN_SECS);
                self.trigger_highlight_slowmo();
                if clacks.len() < MAX_CLACKS_PER_FRAME {
                    clacks.push(ClackEvent {
                        x: to_px(partner_pos.x),
                        y: to_px(partner_pos.y),
                        intensity: 0.95,
                        kind: PlaceableKind::Portal,
                    });
                }
            }
        }

        // GoalBell strike handling
        for g_idx in goal_hits {
            let already_ringing = self.items[g_idx].bounce > 0.2;
            self.items[g_idx].bounce = 1.0;
            if !self.goal_reached {
                self.goal_reached = true;
                self.goal_reached_seq = self.goal_reached_seq.wrapping_add(1);
                self.trigger_highlight_slowmo();
            }
            if !already_ringing && clacks.len() < MAX_CLACKS_PER_FRAME {
                if let Some(rb) = self.bodies.get(self.items[g_idx].body_handle) {
                    let pos = rb.translation();
                    clacks.push(ClackEvent {
                        x: to_px(pos.x),
                        y: to_px(pos.y),
                        intensity: 1.0,
                        kind: PlaceableKind::GoalBell,
                    });
                }
            }
        }

        let raw_impulses = collector.drain_impulses();
        for (c1, c2, impulse) in raw_impulses {
            if clacks.len() >= MAX_CLACKS_PER_FRAME {
                break;
            }
            let e1 = collider_to_idx.get(&c1).map(|&i| &self.items[i]);
            let e2 = collider_to_idx.get(&c2).map(|&i| &self.items[i]);

            let chosen = match (e1, e2) {
                (Some(a), Some(b)) => {
                    if matches!(
                        a.kind,
                        PlaceableKind::Trampoline | PlaceableKind::Portal | PlaceableKind::GoalBell
                    ) || matches!(
                        b.kind,
                        PlaceableKind::Trampoline | PlaceableKind::Portal | PlaceableKind::GoalBell
                    ) {
                        continue;
                    }
                    if a.kind == PlaceableKind::Marble
                        || a.kind == PlaceableKind::Seesaw
                        || a.kind == PlaceableKind::Spinner
                    {
                        a
                    } else if b.kind == PlaceableKind::Marble
                        || b.kind == PlaceableKind::Seesaw
                        || b.kind == PlaceableKind::Spinner
                    {
                        b
                    } else if a.kind.is_dynamic() {
                        a
                    } else {
                        b
                    }
                }
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => continue,
            };

            if matches!(
                chosen.kind,
                PlaceableKind::Trampoline | PlaceableKind::Portal | PlaceableKind::GoalBell
            ) {
                continue;
            }

            let Some(rb) = self.bodies.get(chosen.body_handle) else {
                continue;
            };
            if chosen.kind.is_dynamic() && rb.linvel().norm() < 0.22 && rb.angvel().abs() < 0.4 {
                continue;
            }

            let pos = rb.translation();
            let intensity = ((impulse - 0.045) / 1.4).clamp(0.12, 1.0);
            clacks.push(ClackEvent {
                x: to_px(pos.x),
                y: to_px(pos.y),
                intensity,
                kind: chosen.kind,
            });
        }

        // Freeze bodies that fell far offscreen so they don't keep the 60 FPS simulation loop alive forever
        for entry in &self.items {
            if !entry.kind.is_dynamic() {
                continue;
            }
            if let Some(rb) = self.bodies.get_mut(entry.body_handle) {
                let pos = rb.translation();
                if to_px(pos.y) > 4000.0 || to_px(pos.x).abs() > 12000.0 {
                    rb.set_linvel(vector![0.0, 0.0], false);
                    rb.set_angvel(0.0, false);
                    rb.sleep();
                }
            }
        }

        if self.simulation_started && !self.goal_reached && self.is_simulation_active() {
            self.chain_elapsed_secs += dt_seconds;
        }

        clacks
    }

    pub fn render_states(&self) -> Vec<DominoRenderState> {
        let portal_indices: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(idx, e)| (e.kind == PlaceableKind::Portal).then_some(idx))
            .collect();
        let mut portal_pair_ids: HashMap<usize, u8> = HashMap::new();
        for (pair_idx, &[a, b]) in portal_indices.as_chunks::<2>().0.iter().enumerate() {
            let pid = (pair_idx % 8) as u8;
            portal_pair_ids.insert(a, pid);
            portal_pair_ids.insert(b, pid);
        }

        self.items
            .iter()
            .enumerate()
            .filter_map(|(idx, entry)| {
                let rb = self.bodies.get(entry.body_handle)?;
                let (width, height) = entry.kind.dimensions_px();
                let pos = rb.translation();
                Some(DominoRenderState {
                    id: entry.id,
                    kind: entry.kind,
                    x: to_px(pos.x),
                    y: to_px(pos.y),
                    angle: rb.rotation().angle(),
                    width,
                    height,
                    direction: entry.direction,
                    sleeping: rb.is_sleeping(),
                    bounce: entry.bounce,
                    pair_id: portal_pair_ids.get(&idx).copied(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledge(window_id: u32, x1: f32, x2: f32, y: f32) -> Ledge {
        Ledge {
            window_id,
            x1,
            x2,
            y,
            vx: 0.0,
            vy: 0.0,
            is_screen_floor: false,
        }
    }

    fn floor_ledge(y: f32) -> Ledge {
        Ledge {
            window_id: u32::MAX,
            x1: 0.0,
            x2: 1440.0,
            y,
            vx: 0.0,
            vy: 0.0,
            is_screen_floor: true,
        }
    }

    #[test]
    fn single_domino_stands_stably_on_ledge() {
        let mut world = PhysicsWorld::new();
        world.sync_ledges(vec![ledge(1, 100.0, 600.0, 300.0)], &HashMap::new());
        assert!(world.place_domino(250.0, 295.0, DominoKind::Classic));

        for _ in 0..90 {
            world.step(1.0 / 60.0);
        }

        let states = world.render_states();
        assert_eq!(states.len(), 1);
        assert!(
            states[0].angle.abs() < 0.05,
            "domino should stay upright, got angle {}",
            states[0].angle
        );
        assert!((states[0].y - (300.0 - 23.0)).abs() < 3.0);
    }

    #[test]
    fn chain_of_dominoes_topples_across_single_window() {
        let mut world = PhysicsWorld::new();
        world.sync_ledges(vec![ledge(1, 100.0, 700.0, 300.0)], &HashMap::new());

        let spacing = DominoKind::Classic.spec().auto_spacing_px;
        for i in 0..8 {
            let x = 200.0 + (i as f32) * spacing;
            assert!(world.place_domino(x, 296.0, DominoKind::Classic));
        }

        for _ in 0..10 {
            world.step(1.0 / 60.0);
        }

        assert!(world.knock_first());

        for _ in 0..240 {
            world.step(1.0 / 60.0);
        }

        let states = world.render_states();
        let last = states.last().expect("last domino exists");
        assert!(
            last.angle.abs() > 0.5,
            "last domino in chain should have toppled, got angle {}",
            last.angle
        );
    }

    #[test]
    fn domino_falls_off_upper_window_and_topples_lower_window_without_tunneling() {
        let mut world = PhysicsWorld::new();
        let upper = ledge(1, 100.0, 260.0, 220.0);
        let lower = ledge(2, 240.0, 560.0, 380.0);
        world.sync_ledges(vec![upper, lower, floor_ledge(896.0)], &HashMap::new());

        assert!(world.place_domino(205.0, 218.0, DominoKind::Classic));
        assert!(world.place_domino(230.0, 218.0, DominoKind::Classic));
        assert!(world.place_domino(253.0, 218.0, DominoKind::Classic));

        assert!(world.place_domino(285.0, 378.0, DominoKind::Classic));
        assert!(world.place_domino(309.0, 378.0, DominoKind::Classic));
        assert!(world.place_domino(333.0, 378.0, DominoKind::Classic));

        for _ in 0..10 {
            world.step(1.0 / 60.0);
        }

        assert!(world.knock_first());

        for _ in 0..300 {
            world.step(1.0 / 60.0);
        }

        let states = world.render_states();
        let lower_last = states.last().expect("lower domino exists");
        assert!(
            lower_last.y < 410.0,
            "lower domino should stay on lower window without tunneling, y={}",
            lower_last.y
        );
        assert!(
            lower_last.angle.abs() > 0.45,
            "falling upper domino should trigger lower window chain, got angle {}",
            lower_last.angle
        );
    }

    #[test]
    fn replay_restores_pre_topple_positions() {
        let mut world = PhysicsWorld::new();
        world.sync_ledges(vec![ledge(1, 100.0, 600.0, 300.0)], &HashMap::new());
        assert!(world.place_domino(220.0, 298.0, DominoKind::Classic));
        assert!(world.place_domino(244.0, 298.0, DominoKind::HeavySteel));

        let initial_x: Vec<f32> = world.render_states().iter().map(|d| d.x).collect();
        assert!(world.knock_first());

        for _ in 0..120 {
            world.step(1.0 / 60.0);
        }

        assert!(world.render_states()[0].angle.abs() > 0.4);
        assert!(world.replay());

        let restored = world.render_states();
        assert_eq!(restored.len(), 2);
        assert!(restored[0].angle.abs() < 0.01);
        assert!((restored[0].x - initial_x[0]).abs() < 1.5);
    }

    #[test]
    fn removing_window_causes_domino_to_drop_to_lower_surface() {
        let mut world = PhysicsWorld::new();
        let upper = ledge(1, 100.0, 400.0, 200.0);
        let floor = ledge(2, 0.0, 800.0, 450.0);
        world.sync_ledges(vec![upper, floor], &HashMap::new());
        assert!(world.place_domino(250.0, 198.0, DominoKind::Classic));

        for _ in 0..15 {
            world.step(1.0 / 60.0);
        }
        assert!(world.render_states()[0].y < 200.0);

        world.sync_ledges(vec![floor], &HashMap::new());
        for _ in 0..120 {
            world.step(1.0 / 60.0);
        }

        let dropped_y = world.render_states()[0].y;
        assert!(
            dropped_y > 390.0 && dropped_y < 460.0,
            "domino should drop onto lower floor, got y={}",
            dropped_y
        );
    }

    #[test]
    fn domino_hits_marble_parabolic_fall_topples_lower_domino() {
        let mut world = PhysicsWorld::new();
        let upper = ledge(1, 100.0, 300.0, 220.0);
        let lower = ledge(2, 300.0, 660.0, 340.0);
        world.sync_ledges(vec![upper, lower, floor_ledge(880.0)], &HashMap::new());

        assert!(world.place_item(232.0, 218.0, PlaceableKind::HeavySteel, 1));
        assert!(world.place_item(276.0, 218.0, PlaceableKind::Marble, 1));

        assert!(world.place_item(420.0, 338.0, PlaceableKind::Classic, 1));
        assert!(world.place_item(444.0, 338.0, PlaceableKind::Classic, 1));
        assert!(world.place_item(468.0, 338.0, PlaceableKind::Classic, 1));

        for _ in 0..10 {
            world.step(1.0 / 60.0);
        }

        assert!(world.knock_first());

        for _ in 0..360 {
            world.step(1.0 / 60.0);
        }

        let states = world.render_states();
        let marble = states
            .iter()
            .find(|s| s.kind == PlaceableKind::Marble)
            .expect("marble exists");
        assert!(
            marble.x > 310.0 && marble.y > 260.0,
            "marble should roll off upper edge and fall onto lower window, pos=({}, {})",
            marble.x,
            marble.y
        );

        let last_domino = states.last().expect("last domino exists");
        assert!(
            last_domino.angle.abs() > 0.5,
            "marble parabolic drop should topple lower domino chain, got angle {}",
            last_domino.angle
        );
    }

    #[test]
    fn ramp_bridges_gap_between_windows_for_marble() {
        let mut world = PhysicsWorld::new();
        let left_win = ledge(1, 80.0, 260.0, 240.0);
        let right_win = ledge(2, 340.0, 620.0, 285.0);
        world.sync_ledges(
            vec![left_win, right_win, floor_ledge(880.0)],
            &HashMap::new(),
        );

        assert!(world.place_item(300.0, 268.0, PlaceableKind::Ramp, 1));
        assert!(world.place_item(190.0, 238.0, PlaceableKind::Marble, 1));

        for _ in 0..10 {
            world.step(1.0 / 60.0);
        }
        assert!(world.knock_first());

        let mut reached_right_window = false;
        for _ in 0..240 {
            world.step(1.0 / 60.0);
            if let Some(m) = world
                .render_states()
                .iter()
                .find(|s| s.kind == PlaceableKind::Marble)
            {
                if m.x > 360.0 && m.x < 610.0 && (m.y - (285.0 - 12.0)).abs() < 12.0 {
                    reached_right_window = true;
                }
            }
        }

        assert!(
            reached_right_window,
            "marble should cross gap via ramp and land on right window, final={:?}",
            world
                .render_states()
                .iter()
                .find(|s| s.kind == PlaceableKind::Marble)
        );
    }

    #[test]
    fn trampoline_bounces_falling_marble_across_to_adjacent_window() {
        let mut world = PhysicsWorld::new();
        let lower_pad = ledge(1, 100.0, 320.0, 420.0);
        let target_win = ledge(2, 340.0, 680.0, 370.0);
        world.sync_ledges(
            vec![lower_pad, target_win, floor_ledge(880.0)],
            &HashMap::new(),
        );

        assert!(world.place_item(210.0, 418.0, PlaceableKind::Trampoline, 1));
        assert!(world.place_item(540.0, 368.0, PlaceableKind::Classic, 1));
        world.spawn_item_body(210.0, 310.0, 0.0, PlaceableKind::Marble, 1, None);

        let mut peak_y = f32::MAX;
        let mut trampoline_bounced = false;
        let mut landed_on_target = false;
        for _ in 0..240 {
            let clacks = world.step(1.0 / 60.0);
            if clacks.iter().any(|c| c.kind == PlaceableKind::Trampoline) {
                trampoline_bounced = true;
            }
            if let Some(m) = world
                .render_states()
                .iter()
                .find(|s| s.kind == PlaceableKind::Marble)
            {
                if trampoline_bounced {
                    if m.y < peak_y {
                        peak_y = m.y;
                    }
                    if m.x > 350.0 && m.x < 670.0 && (m.y - (370.0 - 12.0)).abs() < 16.0 {
                        landed_on_target = true;
                    }
                }
            }
        }

        assert!(trampoline_bounced, "trampoline should fire a bounce event");
        assert!(
            peak_y < 330.0,
            "trampoline should launch marble high above target window, peak_y={}",
            peak_y
        );
        assert!(
            landed_on_target,
            "bounced marble should land on higher adjacent window"
        );

        let domino = world
            .render_states()
            .into_iter()
            .find(|s| s.kind == PlaceableKind::Classic)
            .expect("target domino exists");
        assert!(
            domino.angle.abs() > 0.4,
            "bounced marble should topple domino on target window, angle={}",
            domino.angle
        );
    }

    #[test]
    fn seesaw_launches_object_on_opposite_end_via_lever_impact() {
        let mut world = PhysicsWorld::new();
        let base = ledge(1, 120.0, 560.0, 420.0);
        world.sync_ledges(vec![base, floor_ledge(880.0)], &HashMap::new());

        assert!(world.place_item(300.0, 418.0, PlaceableKind::Seesaw, 1));
        assert!(world.place_item(344.0, 392.0, PlaceableKind::Marble, 1));

        for _ in 0..45 {
            world.step(1.0 / 60.0);
        }
        let rested_marble = world
            .render_states()
            .into_iter()
            .find(|s| s.kind == PlaceableKind::Marble)
            .expect("marble exists");
        assert!(
            rested_marble.x > 320.0 && rested_marble.x < 365.0,
            "marble should remain seated on tilted seesaw cup before launch, x={}",
            rested_marble.x
        );

        world.spawn_item_body(246.0, 200.0, 0.0, PlaceableKind::HeavySteel, 1, None);

        let mut min_marble_y = rested_marble.y;
        for _ in 0..180 {
            world.step(1.0 / 60.0);
            if let Some(m) = world
                .render_states()
                .iter()
                .find(|s| s.kind == PlaceableKind::Marble)
            {
                if m.y < min_marble_y {
                    min_marble_y = m.y;
                }
            }
        }

        let lift_px = rested_marble.y - min_marble_y;
        assert!(
            lift_px > 40.0,
            "seesaw lever impact should launch marble upward (>40px), rested_y={}, min_y={}, lift={}",
            rested_marble.y,
            min_marble_y,
            lift_px
        );
    }

    #[test]
    fn replay_restores_mixed_dominoes_and_gadgets_accurately() {
        let mut world = PhysicsWorld::new();
        let upper = ledge(1, 80.0, 420.0, 260.0);
        let lower = ledge(2, 360.0, 740.0, 380.0);
        world.sync_ledges(vec![upper, lower, floor_ledge(880.0)], &HashMap::new());

        assert!(world.place_item(180.0, 258.0, PlaceableKind::Classic, 1));
        assert!(world.place_item(215.0, 258.0, PlaceableKind::Marble, 1));
        assert!(world.place_item(310.0, 305.0, PlaceableKind::Ramp, -1));
        assert!(world.place_item(460.0, 378.0, PlaceableKind::Trampoline, 1));
        assert!(world.place_item(620.0, 378.0, PlaceableKind::Seesaw, 1));

        let before: Vec<(PlaceableKind, f32, f32, f32, i8)> = world
            .render_states()
            .into_iter()
            .map(|s| (s.kind, s.x, s.y, s.angle, s.direction))
            .collect();
        assert_eq!(before.len(), 5);

        assert!(world.knock_first());
        for _ in 0..150 {
            world.step(1.0 / 60.0);
        }

        let moved = world.render_states();
        assert!(
            (moved[0].angle.abs() > 0.4) || (moved[1].x - before[1].1).abs() > 20.0,
            "items should have moved during simulation"
        );

        assert!(world.replay());
        let after: Vec<(PlaceableKind, f32, f32, f32, i8)> = world
            .render_states()
            .into_iter()
            .map(|s| (s.kind, s.x, s.y, s.angle, s.direction))
            .collect();

        assert_eq!(after.len(), before.len());
        for (b, a) in before.iter().zip(after.iter()) {
            assert_eq!(b.0, a.0, "kind should match after replay");
            assert!((b.1 - a.1).abs() < 1.5, "x mismatch: {} vs {}", b.1, a.1);
            assert!((b.2 - a.2).abs() < 1.5, "y mismatch: {} vs {}", b.2, a.2);
            assert!(
                (b.3 - a.3).abs() < 0.05,
                "angle mismatch: {} vs {}",
                b.3,
                a.3
            );
            assert_eq!(b.4, a.4, "direction should match after replay");
        }
    }

    #[test]
    fn spinner_rotates_on_impact_and_cleans_up_on_clear() {
        let mut world = PhysicsWorld::new();
        world.sync_ledges(vec![floor_ledge(880.0)], &HashMap::new());

        assert!(world.place_item(400.0, 360.0, PlaceableKind::Spinner, 1));
        // Drop a heavy domino off-center onto the right blade of the spinner
        world.spawn_item_body(422.0, 260.0, 0.0, PlaceableKind::HeavySteel, 1, None);

        let mut max_spin = 0.0_f32;
        for _ in 0..120 {
            world.step(1.0 / 60.0);
            if let Some(s) = world
                .render_states()
                .iter()
                .find(|i| i.kind == PlaceableKind::Spinner)
            {
                max_spin = max_spin.max(s.angle.abs());
            }
        }
        assert!(
            max_spin > 0.25,
            "spinner should rotate noticeably on blade impact, max_spin={}",
            max_spin
        );

        world.clear_all();
        assert_eq!(world.domino_count(), 0);
    }

    #[test]
    fn portal_pair_teleports_marble_to_partner_exit() {
        let mut world = PhysicsWorld::new();
        let top = ledge(1, 100.0, 500.0, 260.0);
        let bottom = ledge(2, 520.0, 920.0, 520.0);
        world.sync_ledges(vec![top, bottom, floor_ledge(880.0)], &HashMap::new());

        assert!(world.place_item(300.0, 258.0, PlaceableKind::Portal, 1));
        assert!(world.place_item(620.0, 518.0, PlaceableKind::Portal, 1));
        assert!(world.place_item(210.0, 258.0, PlaceableKind::Marble, 1));

        let states = world.render_states();
        let portal_pairs: Vec<Option<u8>> = states
            .iter()
            .filter(|s| s.kind == PlaceableKind::Portal)
            .map(|s| s.pair_id)
            .collect();
        assert_eq!(portal_pairs, vec![Some(0), Some(0)]);

        assert!(world.knock_first());
        let mut teleported = false;
        let mut saw_portal_clack = false;
        for _ in 0..180 {
            let clacks = world.step(1.0 / 60.0);
            if clacks.iter().any(|c| c.kind == PlaceableKind::Portal) {
                saw_portal_clack = true;
            }
            if let Some(m) = world
                .render_states()
                .iter()
                .find(|s| s.kind == PlaceableKind::Marble)
            {
                if m.x > 610.0 && m.y > 420.0 {
                    teleported = true;
                    break;
                }
            }
        }
        assert!(
            teleported,
            "marble should teleport from entry portal to exit portal"
        );
        assert!(
            saw_portal_clack,
            "portal teleport should emit Portal clack event"
        );
    }

    #[test]
    fn goal_bell_records_completion_triggers_slowmo_and_resets_on_replay() {
        let mut world = PhysicsWorld::new();
        world.set_auto_slow_mo(true);
        let base = ledge(1, 120.0, 520.0, 320.0);
        world.sync_ledges(vec![base, floor_ledge(880.0)], &HashMap::new());

        assert!(world.place_item(200.0, 318.0, PlaceableKind::Marble, 1));
        assert!(world.place_item(290.0, 318.0, PlaceableKind::GoalBell, 1));

        assert!(!world.run_stats().goal_reached);
        assert!(world.knock_first());

        let mut saw_goal_clack = false;
        let mut saw_slowmo = false;
        for _ in 0..180 {
            let clacks = world.step(1.0 / 60.0);
            if clacks.iter().any(|c| c.kind == PlaceableKind::GoalBell) {
                saw_goal_clack = true;
            }
            if world.run_stats().slowmo_active {
                saw_slowmo = true;
            }
            if world.run_stats().goal_reached {
                break;
            }
        }

        let stats = world.run_stats();
        assert!(stats.goal_reached, "goal bell should mark goal_reached");
        assert_eq!(stats.goal_reached_seq, 1);
        assert!(saw_goal_clack, "goal bell should emit GoalBell clack event");
        assert!(saw_slowmo, "auto slow-mo should trigger on goal bell hit");

        assert!(world.replay());
        assert!(!world.run_stats().goal_reached);
        assert!(!world.run_stats().slowmo_active);
    }

    #[test]
    fn auto_fill_populates_multi_window_course_with_goal_bell() {
        let mut world = PhysicsWorld::new();
        let w1 = ledge(1, 80.0, 420.0, 220.0);
        let w2 = ledge(2, 460.0, 840.0, 320.0);
        world.sync_ledges(vec![w1, w2, floor_ledge(880.0)], &HashMap::new());

        let count = world.auto_fill_ledges(PlaceableKind::HeavySteel);
        assert!(
            count >= 8,
            "auto_fill should place multiple items, got {}",
            count
        );
        let states = world.render_states();
        assert!(
            states.iter().any(|s| s.kind == PlaceableKind::HeavySteel),
            "should use selected domino kind"
        );
        assert!(
            states.iter().any(|s| s.kind == PlaceableKind::GoalBell),
            "should place a GoalBell at course end"
        );
        assert!(world.can_replay());
    }

    #[test]
    fn course_export_import_round_trips_and_rejects_invalid_docs() {
        let mut world = PhysicsWorld::new();
        let display = DisplayBounds {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let w1 = ledge(1, 100.0, 500.0, 300.0);
        world.sync_ledges(vec![w1, floor_ledge(896.0)], &HashMap::new());

        world.set_gravity(GravityPreset::Moon);
        assert!(world.place_item(200.0, 298.0, PlaceableKind::Classic, 1));
        assert!(world.place_item(280.0, 298.0, PlaceableKind::GoalBell, 1));

        let doc = world.export_course(display).expect("export course");
        assert_eq!(doc.version, COURSE_SCHEMA_VERSION);
        assert_eq!(doc.gravity, GravityPreset::Moon);
        assert_eq!(doc.items.len(), 2);

        world.clear_all();
        assert_eq!(world.domino_count(), 0);

        let imported = world
            .import_course(doc.clone(), display)
            .expect("import course");
        assert_eq!(imported, 2);
        assert_eq!(world.domino_count(), 2);

        // Reject unsupported schema version
        let mut bad_ver = doc.clone();
        bad_ver.version = 99;
        assert!(world.import_course(bad_ver, display).is_err());

        // Reject non-finite coordinates
        let mut bad_nan = doc;
        bad_nan.items[0].x_norm = f32::NAN;
        assert!(world.import_course(bad_nan, display).is_err());
    }
}
