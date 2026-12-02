//! `with_logical_wheel`: a wheel turned "down" scrolls a rotated UI down,
//! whatever the rotation; it is the default, and turning it off rotates
//! wheel deltas like any other vector.

use egui::{Event, MouseWheelSource, MouseWheelUnit, Plugin, Pos2, Rect, Vec2, ViewportId};
use egui_rotate::{Rotation, RotationPlugin};

fn wheel_after(plugin: &mut RotationPlugin, delta: Vec2) -> Vec2 {
    let ctx = egui::Context::default();
    let mut raw = egui::RawInput {
        viewport_id: ViewportId::ROOT,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
        events: vec![Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta,
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: MouseWheelSource::Unknown,
        }],
        ..Default::default()
    };
    plugin.input_hook(&ctx, &mut raw);
    let mut out = egui::FullOutput::default();
    plugin.output_hook(&ctx, &mut out);
    match &raw.events[0] {
        Event::MouseWheel { delta, .. } => *delta,
        other => panic!("expected a wheel event, got {other:?}"),
    }
}

#[test]
fn a_wheel_keeps_its_axes_by_default() {
    let down = Vec2::new(0.0, -1.0);
    for rotation in [
        Rotation::None,
        Rotation::CW90,
        Rotation::CW180,
        Rotation::CW270,
    ] {
        let mut plugin = RotationPlugin::new(rotation);
        assert!(plugin.logical_wheel());
        assert_eq!(wheel_after(&mut plugin, down), down, "{rotation:?}");
    }
}

#[test]
fn turned_off_a_wheel_is_rotated_like_a_vector() {
    let mut plugin = RotationPlugin::new(Rotation::CW90).with_logical_wheel(false);
    assert!(!plugin.logical_wheel());
    let down = Vec2::new(0.0, -1.0);
    assert_eq!(
        wheel_after(&mut plugin, down),
        Rotation::CW90.transform_vec(down)
    );
}

#[test]
fn inverse_transform_vec_undoes_transform_vec() {
    let v = Vec2::new(2.5, -1.5);
    for rotation in [
        Rotation::None,
        Rotation::CW90,
        Rotation::CW180,
        Rotation::CW270,
    ] {
        assert_eq!(
            rotation.inverse_transform_vec(rotation.transform_vec(v)),
            v,
            "{rotation:?}"
        );
    }
}
