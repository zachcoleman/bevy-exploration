use bevy::prelude::*;

pub fn spawn_basic_scene(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            // Kept low and pointed straight down so it only gently brightens the
            // tops; the (dominant) ambient light does the even, angle-independent
            // work. Vertical faces get only ambient, so they look the same from
            // any camera rotation.
            illuminance: light_consts::lux::FULL_DAYLIGHT * 0.15,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..Default::default()
        },
        Transform::from_xyz(0.0, 20.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
        Name::new("Light"),
    ));
}
