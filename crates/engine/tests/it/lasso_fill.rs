//! The lasso fill command: a freehand loop fills its inside with the brush's colour, respects masks and is one undo step

use serde_json::{Value, json};
use texturecraft_engine::core::Channel;
use texturecraft_engine::geom::glam::Vec2;
use texturecraft_engine::geom::primitives;
use texturecraft_engine::{Session, execute};

const RES: f32 = 256.0;

fn session() -> Session {
    let mut s = Session::new_project("t", primitives::sphere(1.0, 48, 24), "builtin:test", None, 256).unwrap();
    s.viewport = Vec2::new(400.0, 400.0);
    s.camera.yaw = 0.0;
    s.camera.pitch = 0.0;
    s.update();
    execute(&mut s, "tool.material", &json!({"channel": "baseColor", "color": [1.0, 0.0, 0.0]})).unwrap();
    s
}

fn red_uv(s: &Session, u: f32, v: f32) -> bool {
    let c = s.caches[0].composite.value(Channel::BaseColor, (u * RES) as u32, (v * RES) as u32);
    c[0] > 0.85 && c[1] < 0.15
}

/// Is the surface under a viewport point painted red?
fn red_at(s: &Session, x: f32, y: f32) -> bool {
    let hit = s.pick(Vec2::new(x, y), s.viewport).unwrap();
    red_uv(s, hit.uv.x, hit.uv.y)
}

#[test]
fn lasso_fill_covers_the_loop_in_the_2d_view_and_undoes_in_one_step() {
    let mut s = session();
    let steps = s.history_labels().len();

    let result = execute(&mut s, "tool.lassoFill", &json!({"uvPoints": [[0.3, 0.3], [0.7, 0.3], [0.7, 0.7], [0.3, 0.7]]})).unwrap();

    assert!(result["filledTiles"].as_u64().unwrap() > 0);
    assert!(red_uv(&s, 0.5, 0.5) && red_uv(&s, 0.35, 0.65));
    assert!(!red_uv(&s, 0.2, 0.5) && !red_uv(&s, 0.5, 0.85));
    assert_eq!(s.history_labels().len(), steps + 1, "one undo step");
    assert_eq!(s.undo_label(), Some("Lasso fill"));

    execute(&mut s, "edit.undo", &Value::Null).unwrap();
    assert!(!red_uv(&s, 0.5, 0.5), "undo restores the texture");
}

#[test]
fn lasso_fill_on_the_surface_fills_the_visible_loop_only() {
    let mut s = session();

    execute(&mut s, "tool.lassoFill", &json!({"points": [[160, 160], [240, 160], [240, 240], [160, 240]], "viewport": [400, 400]})).unwrap();

    assert!(red_at(&s, 200.0, 200.0));
    assert!(!red_at(&s, 200.0, 125.0) && !red_at(&s, 275.0, 200.0));
    s.camera.yaw = std::f32::consts::PI;
    assert!(!red_at(&s, 200.0, 200.0), "the far side, hidden from the camera, stays clean");
}

#[test]
fn lasso_fill_respects_a_layer_mask() {
    let mut s = session();
    let layer = execute(&mut s, "layer.add.fill", &json!({"color": [1.0, 1.0, 1.0]})).unwrap()["layer"].clone();
    execute(&mut s, "mask.add.black", &json!({})).unwrap();

    // Reveal the square in the black mask, then fill the wider loop on the layer's content
    execute(&mut s, "layer.select", &json!({"layer": layer, "target": "mask"})).unwrap();
    execute(&mut s, "tool.material", &json!({"maskValue": 1.0})).unwrap();
    execute(&mut s, "tool.lassoFill", &json!({"uvPoints": [[0.3, 0.3], [0.7, 0.3], [0.7, 0.7], [0.3, 0.7]]})).unwrap();
    execute(&mut s, "layer.select", &json!({"layer": layer})).unwrap();
    execute(&mut s, "tool.material", &json!({"channel": "baseColor", "color": [1.0, 0.0, 0.0]})).unwrap();
    execute(&mut s, "tool.lassoFill", &json!({"uvPoints": [[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]]})).unwrap();

    assert!(red_uv(&s, 0.5, 0.5), "the loop shows where the mask is white");
    assert!(!red_uv(&s, 0.15, 0.15), "the part of the loop under the black mask stays hidden");
}

#[test]
fn a_lasso_fill_needs_three_points_and_changes_nothing_otherwise() {
    let mut s = session();
    let steps = s.history_labels();

    assert!(execute(&mut s, "tool.lassoFill", &json!({"uvPoints": [[0.2, 0.2], [0.8, 0.8]]})).is_err());
    assert!(execute(&mut s, "tool.lassoFill", &json!({})).is_err());
    assert_eq!(s.history_labels(), steps);
}
