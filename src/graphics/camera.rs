use bevy::{camera::ScalingMode, prelude::*};


pub fn setup_camera(mut commands: Commands) {
    info!("正在设置摄像机和光源...");
    
    commands.insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.1)));
    
    // 等轴测视角（45度角，看起来像俯视但能看到高度）
    // 这个角度避免大量墙体遮挡，同时保持3D感
    let map_center = Vec3::new(3.5, 1.5, 3.5);  // 抬高看向点
    
    // 摄像机位置：从右上方俯视（45度角）
    // X和Z相等意味着45度角的对角线
    let cam_pos = Vec3::new(9.0, 11.0, 9.0);  // 降低一点摄像机高度，使得看向角更陡峭
    
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            // 调整视野高度以适应地图大小和倾斜角度
            scaling_mode: ScalingMode::FixedVertical { viewport_height: 14.0 },
            ..OrthographicProjection::default_3d()
        }),
        // 关键：摄像机从右上方看向地图中心
        Transform::from_translation(cam_pos).looking_at(map_center, Vec3::Y),
    ));

    // 光源也从类似角度照射，避免过深的阴影
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.9),
            illuminance: 15000.0,  // 稍微提高以补偿斜角光
            shadows_enabled: true,
            ..default()
        },
        // 光源位置与摄像机类似但更高一些，避免侧面光太强
        Transform::from_xyz(8.0, 12.0, 8.0).looking_at(map_center, Vec3::Y),
    ));

    // 增加补充光源，消除暗角
    commands.spawn(AmbientLight {
        color: Color::srgb(1.0, 1.0, 1.0),
        brightness: 1000.0,  // 略微提高以补偿斜视的阴影
        ..default()
    });
    
    info!("摄像机和光源设置完毕 - 等轴测视角");
}