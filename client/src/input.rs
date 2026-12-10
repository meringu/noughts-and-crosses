use bevy::{input::touch::TouchPhase, prelude::*, window::PrimaryWindow};

use crate::board::{ClickEvent, HoverEvent};

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update);
    }
}

fn update(
    camera_query: Single<(&Camera, &GlobalTransform)>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut ev_click: MessageWriter<ClickEvent>,
    mut ev_hover: MessageWriter<HoverEvent>,
    mut touch_evr: MessageReader<TouchInput>,
) {
    let (camera, camera_global_transform) = *camera_query;

    let mut click_position = None;

    // read touches
    for ev in touch_evr.read() {
        if ev.phase == TouchPhase::Started {
            click_position = Some(ev.position);
        }
    }

    // read mouse clicks
    if buttons.just_pressed(MouseButton::Left) {
        if let Some(pos) = window.cursor_position() {
            click_position = Some(pos);
        }
    }

    // process hover
    if let Some(pos) = window.cursor_position() {
        if let Ok(ray) = camera.viewport_to_world(camera_global_transform, pos) {
            if let Some(distance) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) {
                let point = ray.get_point(distance);
                ev_hover.write(HoverEvent(point));
            }
        }
    }

    // process the latest touch or mouse click
    if let Some(pos) = click_position {
        if let Ok(ray) = camera.viewport_to_world(camera_global_transform, pos) {
            if let Some(distance) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) {
                let point = ray.get_point(distance);
                ev_click.write(ClickEvent(point));
            }
        }
    }
}
