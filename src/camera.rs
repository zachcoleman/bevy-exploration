use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

/// camera plugin (used to navigate a map)
pub struct CameraPlayerPlugin;
impl Plugin for CameraPlayerPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<CameraLookAt>()
            .insert_resource(CameraSettings {
                speed: 20.0,
                y_bounds: (3.0, 30.0),
                starting_pos: Vec3::new(20., 20., 20.),
            })
            .add_systems(Startup, (spawn_camera, spawn_cursor))
            .add_systems(Update, (key_moves, scroll_wheel_zoom));
    }
}

/// camera settings
#[derive(Resource)]
pub struct CameraSettings {
    speed: f32,
    y_bounds: (f32, f32),
    starting_pos: Vec3,
}
impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            speed: 10.0,
            y_bounds: (3.0, 30.0),
            starting_pos: Vec3::new(5., 5., 5.),
        }
    }
}

/// component to track where the camera is looking
#[derive(Clone, Component, Default, Reflect)]
#[reflect(Component)]
pub struct CameraLookAt {
    pub target: Vec3,
}

/// marker component for the camera
#[derive(Component)]
pub struct CameraPlayer;

/// marker component for the cursor
#[derive(Component)]
pub struct CameraCursor;

/// spawn camera by default starts w/ set distance and looking at 45 degrees to ground
pub fn spawn_camera(settings: Res<CameraSettings>, mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(settings.starting_pos).looking_at(Vec3::ZERO, Vec3::Y),
        CameraPlayer,
        CameraLookAt::default(),
    ));
}

pub fn spawn_cursor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.1))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(1., 1., 1., 0.05),
            ..Default::default()
        })),
        Transform::from_translation(Vec3::new(0., 0.25, 0.)),
        CameraCursor,
    ));
}

/// move the camera based on input (WASD+QE+space+lshift+scroll)
fn key_moves(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    settings: Res<CameraSettings>,
    mut camera_transform: Query<(&mut Transform, &mut CameraLookAt), With<CameraPlayer>>,
    mut cursor_transform: Query<&mut Transform, (With<CameraCursor>, Without<CameraPlayer>)>,
) {
    let Ok((mut camera_transform, mut look_at)) = camera_transform.single_mut() else {
        return;
    };
    let Ok(mut cursor_transform) = cursor_transform.single_mut() else {
        return;
    };

    let mut cam_delta = Vec3::ZERO;
    let mut look_delta = Vec3::ZERO;

    let local_z = camera_transform.local_z();
    let forward = -Vec3::new(local_z.x, 0., local_z.z);
    let right = Vec3::new(local_z.z, 0., -local_z.x);
    let vertical_ratio = (settings.starting_pos.x.powi(2) + settings.starting_pos.z.powi(2)).sqrt()
        / settings.starting_pos.y.abs();

    for key in keys.get_pressed() {
        match key {
            KeyCode::KeyW => {
                cam_delta = forward * settings.speed * time.delta_secs();
                look_delta = cam_delta;
            }
            KeyCode::KeyS => {
                cam_delta = -forward * settings.speed * time.delta_secs();
                look_delta = cam_delta;
            }
            KeyCode::KeyA => {
                cam_delta = -right * settings.speed * time.delta_secs();
                look_delta = cam_delta;
            }
            KeyCode::KeyD => {
                cam_delta = right * settings.speed * time.delta_secs();
                look_delta = cam_delta;
            }
            KeyCode::Space => {
                cam_delta = Vec3::Y * settings.speed * time.delta_secs();
                look_delta =
                    forward.normalize() * settings.speed * time.delta_secs() * vertical_ratio;
            }
            KeyCode::ShiftLeft => {
                cam_delta = -Vec3::Y * settings.speed * time.delta_secs();
                look_delta =
                    -forward.normalize() * settings.speed * time.delta_secs() * vertical_ratio;
            }
            KeyCode::KeyQ => {
                camera_transform.rotate_around(
                    look_at.target,
                    Quat::from_rotation_y(-0.1 * settings.speed * time.delta_secs()),
                );
            }
            KeyCode::KeyE => {
                camera_transform.rotate_around(
                    look_at.target,
                    Quat::from_rotation_y(0.1 * settings.speed * time.delta_secs()),
                );
            }
            _ => {}
        }

        // update camera position
        if (camera_transform.translation + cam_delta).y < settings.y_bounds.0
            || settings.y_bounds.1 < (camera_transform.translation + cam_delta).y
        {
            cam_delta = Vec3::ZERO;
            look_delta = Vec3::ZERO;
        }
        camera_transform.translation += cam_delta;
        look_at.target += look_delta;
        cursor_transform.translation += look_delta;
    }
}

fn scroll_wheel_zoom(
    mut scroll: MessageReader<MouseWheel>,
    time: Res<Time>,
    settings: Res<CameraSettings>,
    mut query_transform: Query<&mut Transform, With<CameraPlayer>>,
) {
    let mut cam_delta = Vec3::ZERO;
    let Ok(mut transform) = query_transform.single_mut() else {
        return;
    };
    for ev in scroll.read() {
        match ev.unit {
            bevy::input::mouse::MouseScrollUnit::Line => {
                cam_delta = transform.local_z() * settings.speed * 5. * time.delta_secs() * ev.y;
            }
            bevy::input::mouse::MouseScrollUnit::Pixel => {
                cam_delta = transform.local_z() * settings.speed * time.delta_secs() * ev.y;
            }
        }
    }
    if (transform.translation + cam_delta).y > settings.y_bounds.0
        && settings.y_bounds.1 > (transform.translation + cam_delta).y
    {
        transform.translation += cam_delta;
    }
}
