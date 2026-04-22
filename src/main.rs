
use bevy::app::*;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::window::ExitCondition;
use bevy::window::*;
use bevy_inspector_egui::bevy_egui::*;
use bevy_inspector_egui::quick::*;

    fn setup(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut cam_settings: ResMut<CameraSettings>,
    ) {
        
        let plane = Plane3d::default().mesh().size(15., 15.);
        commands.spawn( (
            Mesh3d(meshes.add(plane)),
            MeshMaterial3d(materials.add(Color::linear_rgb(0.2f32, 0.2f32, 0.2f32))),
            Transform::from_rotation(Quat::from_rotation_y(0_f32))
        ));

        //

            // cube
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
                MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
                Transform::from_xyz(0.0, 1., 0.0),
            ));
            // light
            commands.spawn((
                PointLight {
                    shadows_enabled: true,
                    ..default()
                },
                Transform::from_xyz(4.0, 8.0, 4.0),
            ));
    
            // camera
            let entity = commands.spawn((
                Camera3d::default(),
                Transform::from_xyz(-2.5, 0., 9.0)
                    .looking_at(Vec3::ZERO, Vec3::Y)
            ));

            cam_settings.cam_entity = Some(entity.id())
    }
    
    fn input_receiver(
        mut commands: Commands,
        mut cam_settings: ResMut<CameraSettings>,
        key_input: Res<ButtonInput<KeyCode>>,
        mut query: Query<&mut Transform, With<Camera3d>>
    ) {
        println!("XD");

        if key_input.just_pressed(KeyCode::KeyJ) { cam_settings.rotation += 10. };
        if key_input.just_pressed(KeyCode::KeyK) { cam_settings.rotation += -10. };
        
        let angle = std::f32::consts::PI * (cam_settings.rotation / 180.);

        println!("{}", cam_settings.rotation);
        for mut transform in &mut query {

            let new = Transform::from_xyz(angle.cos() * -5., 4., angle.sin() * -4., );
            transform.translation = new.translation;
            transform.rotation = new.rotation;
            transform.scale = new.scale;
            
            transform.look_at(Vec3::ZERO, Vec3::Y);
        }
    }

#[derive(Resource)]
struct CameraSettings {
    rotation: f32,
    cam_entity: Option<Entity>
}

fn main() {
    let mut app = App::new();
    let mut plugins = 
    
    DefaultPlugins
        .set(WindowPlugin {

        primary_window: Some(Window {
            present_mode: PresentMode::AutoVsync,
            mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            resolution: WindowResolution::new(2560_f32, 1440_f32),
            ..Default::default()
        }),

        // Whether to exit the app when there are no open windows.
        exit_condition: ExitCondition::OnPrimaryClosed,

        // Whether to close windows when they are requested to be closed (i.e. when the close button is pressed).
        close_when_requested: true,
    });

    app.add_plugins(plugins)

        .add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::new())
        //.add_plugins(ResourceInspectorPlugin::Configuration<>)
        .insert_resource(CameraSettings { rotation: 0_f32, cam_entity: None })
        .add_systems(Startup, setup)
        .add_systems(Update, input_receiver.run_if(resource_changed::<ButtonInput<KeyCode>>));

    app.run();
}