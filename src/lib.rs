use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Resource)]
struct Art { atlas: Handle<Image>, layout: Handle<TextureAtlasLayout> }
#[derive(Resource)]
struct Yard {
    cash: i32, metal: i32, engines: u32, tyres: u32, electronics: u32,
    selected: Option<Entity>, purchases: u32, message: String,
}
impl Default for Yard {
    fn default() -> Self {
        Self { cash: 4800, metal: 0, engines: 0, tyres: 0, electronics: 0,
            selected: None, purchases: 0, message: "Click a vehicle, then inspect it.".into() }
    }
}
#[derive(Component)]
struct Vehicle {
    name: String, kind: String, condition: u8, value: i32,
    clean: usize, wreck: usize, inspected: bool, stripped: bool,
    crushed: bool, sold: bool, size: f32,
}
#[derive(Component)] struct Forklift;
#[derive(Component)] enum Hud { Cash, Inventory, Inspector }

fn build_app() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.10,0.12,0.11)))
        .init_resource::<Yard>()
        .add_plugins(DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(WindowPlugin { primary_window: Some(Window {
                title: "Rustbelt Auto Salvage".into(),
                resolution: (1440,900).into(),
                canvas: Some("#bevy-canvas".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }), ..default() }))
        .add_systems(Startup, setup)
        .add_systems(Update,(move_forklift,select_vehicle,actions,update_hud,highlight).chain())
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>, mut yard: ResMut<Yard>) {
    commands.spawn(Camera2d);
    let atlas=assets.load("vehicles/vehicle_atlas.webp");
    let layout=layouts.add(TextureAtlasLayout::from_grid(UVec2::new(64,64),3,4,None,None));
    commands.insert_resource(Art{atlas:atlas.clone(),layout:layout.clone()});
    let mut ground=Sprite::from_image(assets.load("world/yard.webp"));
    ground.custom_size=Some(Vec2::new(1200.0,800.0));
    commands.spawn((ground,Transform::from_xyz(0.0,0.0,-20.0)));
    commands.spawn((Sprite{image:assets.load("world/forklift.webp"),custom_size:Some(Vec2::splat(64.0)),..default()},
        Transform::from_xyz(-350.0,-230.0,4.0),Forklift));

    // Clean / abandoned pairs: sedan, pickup, medium truck, SUV, sport, box truck.
    let stock=[
        ("Blue Sedan","Sedan",1,0,1,420,58.0,-120.0,80.0,38),
        ("Red Pickup","Pickup",3,2,3,680,62.0,40.0,80.0,29),
        ("White Medium Truck","Medium Truck",5,4,5,1150,88.0,220.0,80.0,43),
        ("Green SUV","SUV",7,6,7,760,66.0,390.0,80.0,34),
        ("Yellow Sports Car","Sports Car",8,8,9,2100,58.0,-120.0,-150.0,91),
        ("Brown Box Truck","Box Truck",11,10,11,1400,86.0,40.0,-150.0,48),
        ("Green SUV - Trade-in","SUV",6,6,7,900,66.0,220.0,-150.0,84),
        ("Blue Sedan - Trade-in","Sedan",0,0,1,520,58.0,390.0,-150.0,79),
    ];
    for (name,kind,frame,clean,wreck,value,size,x,y,condition) in stock {
        let id=spawn_vehicle(&mut commands,&atlas,&layout,name,kind,frame,clean,wreck,value,size,x,y,condition);
        if yard.selected.is_none(){yard.selected=Some(id);}
    }
    spawn_hud(&mut commands);
}

fn spawn_vehicle(commands:&mut Commands,atlas:&Handle<Image>,layout:&Handle<TextureAtlasLayout>,
    name:&str,kind:&str,frame:usize,clean:usize,wreck:usize,value:i32,size:f32,x:f32,y:f32,condition:u8)->Entity{
    let mut sprite=Sprite::from_atlas_image(atlas.clone(),TextureAtlas{layout:layout.clone(),index:frame});
    sprite.custom_size=Some(Vec2::splat(size));
    commands.spawn((sprite,Transform::from_xyz(x,y,2.0),Vehicle{
        name:name.into(),kind:kind.into(),condition,value,clean,wreck,
        inspected:false,stripped:false,crushed:false,sold:false,size,
    })).id()
}

fn spawn_hud(commands:&mut Commands){
    commands.spawn((Node{position_type:PositionType::Absolute,left:Val::Px(0.0),top:Val::Px(0.0),
        width:Val::Percent(100.0),height:Val::Px(64.0),padding:UiRect::axes(Val::Px(22.0),Val::Px(8.0)),
        flex_direction:FlexDirection::Row,justify_content:JustifyContent::SpaceBetween,
        align_items:AlignItems::Center,..default()},BackgroundColor(Color::srgba(0.045,0.06,0.052,0.96)),ZIndex(20)))
    .with_children(|bar|{
        bar.spawn((Text::new("RUSTBELT / AUTO SALVAGE"),TextFont{font_size:23.0,..default()},TextColor(Color::srgb(0.90,0.74,0.43))));
        bar.spawn((Text::new("$4,800 | DAY 1"),TextFont{font_size:20.0,..default()},TextColor(Color::srgb(0.88,0.91,0.84)),Hud::Cash));
    });
    commands.spawn((Node{position_type:PositionType::Absolute,left:Val::Px(18.0),top:Val::Px(86.0),width:Val::Px(240.0),
        padding:UiRect::all(Val::Px(14.0)),flex_direction:FlexDirection::Column,row_gap:Val::Px(8.0),..default()},
        BackgroundColor(Color::srgba(0.045,0.06,0.052,0.93)),ZIndex(20)))
    .with_children(|p|{
        p.spawn((Text::new("SALVAGE INVENTORY"),TextFont{font_size:17.0,..default()},TextColor(Color::srgb(0.90,0.74,0.43))));
        p.spawn((Text::new("Metal: 0 kg\nEngines: 0\nTyres: 0\nElectronics: 0"),TextFont{font_size:15.0,..default()},
            TextColor(Color::srgb(0.85,0.88,0.82)),Hud::Inventory));
    });
    commands.spawn((Node{position_type:PositionType::Absolute,right:Val::Px(18.0),top:Val::Px(86.0),width:Val::Px(290.0),
        min_height:Val::Px(360.0),padding:UiRect::all(Val::Px(15.0)),flex_direction:FlexDirection::Column,
        row_gap:Val::Px(9.0),..default()},BackgroundColor(Color::srgba(0.045,0.06,0.052,0.94)),ZIndex(20)))
    .with_children(|p|{
        p.spawn((Text::new("VEHICLE INSPECTOR"),TextFont{font_size:18.0,..default()},TextColor(Color::srgb(0.90,0.74,0.43))));
        p.spawn((Text::new("Select a vehicle to view details."),TextFont{font_size:15.0,..default()},
            TextColor(Color::srgb(0.86,0.89,0.83)),Hud::Inspector));
    });
    commands.spawn((Node{position_type:PositionType::Absolute,left:Val::Px(0.0),bottom:Val::Px(0.0),width:Val::Percent(100.0),
        min_height:Val::Px(62.0),padding:UiRect::axes(Val::Px(14.0),Val::Px(8.0)),
        align_items:AlignItems::Center,justify_content:JustifyContent::Center,..default()},
        BackgroundColor(Color::srgba(0.045,0.06,0.052,0.96)),ZIndex(20)))
    .with_children(|bar|{
        bar.spawn((Text::new("WASD MOVE | CLICK SELECT | E INSPECT | R STRIP | F RESTORE | V SELL WHOLE | C CRUSH | X SELL SCRAP | B BUY"),
            TextFont{font_size:13.0,..default()},TextColor(Color::srgb(0.82,0.85,0.79))));
    });
}

fn move_forklift(time:Res<Time>,keys:Res<ButtonInput<KeyCode>>,mut q:Query<&mut Transform,With<Forklift>>){
    let Ok(mut t)=q.single_mut() else{return;};
    let mut d=Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW)||keys.pressed(KeyCode::ArrowUp){d.y+=1.0;}
    if keys.pressed(KeyCode::KeyS)||keys.pressed(KeyCode::ArrowDown){d.y-=1.0;}
    if keys.pressed(KeyCode::KeyA)||keys.pressed(KeyCode::ArrowLeft){d.x-=1.0;}
    if keys.pressed(KeyCode::KeyD)||keys.pressed(KeyCode::ArrowRight){d.x+=1.0;}
    if d.length_squared()>0.0{
        let speed=if keys.pressed(KeyCode::ShiftLeft){310.0}else{210.0};
        t.translation+=(d.normalize()*speed*time.delta_secs()).extend(0.0);
        t.translation.x=t.translation.x.clamp(-550.0,550.0);
        t.translation.y=t.translation.y.clamp(-350.0,350.0);
    }
}

fn select_vehicle(mouse:Res<ButtonInput<MouseButton>>,windows:Query<&Window,With<PrimaryWindow>>,
    cameras:Query<(&Camera,&GlobalTransform),With<Camera2d>>,
    vehicles:Query<(Entity,&Transform,&Vehicle,&Visibility)>,mut yard:ResMut<Yard>){
    if !mouse.just_pressed(MouseButton::Left){return;}
    let Ok(w)=windows.single() else{return;};
    let Some(cursor)=w.cursor_position() else{return;};
    let Ok((cam,ct))=cameras.single() else{return;};
    let Ok(world)=cam.viewport_to_world_2d(ct,cursor) else{return;};
    let mut nearest:Option<(Entity,f32)>=None;
    for (id,t,v,vis) in &vehicles{
        if *vis==Visibility::Hidden||v.sold||v.crushed{continue;}
        let dist=world.distance(t.translation.truncate());
        if dist<v.size*0.68&&nearest.map(|(_,best)|dist<best).unwrap_or(true){nearest=Some((id,dist));}
    }
    if let Some((id,_))=nearest{yard.selected=Some(id);yard.message="Vehicle selected. Press E to inspect it.".into();}
}

fn actions(mut commands:Commands,keys:Res<ButtonInput<KeyCode>>,mut yard:ResMut<Yard>,art:Res<Art>,
    mut q:Query<(Entity,&mut Vehicle,&mut Sprite,&mut Visibility)>){
    if keys.just_pressed(KeyCode::KeyB){
        if yard.cash<450{yard.message="Not enough cash for an auction vehicle ($450).".into();}
        else{yard.cash-=450;yard.purchases+=1;let x=-400.0+(yard.purchases%5)as f32*95.0;
            yard.selected=Some(spawn_vehicle(&mut commands,&art.atlas,&art.layout,&format!("Auction Sedan #{}",yard.purchases),
                "Sedan",0,0,1,620,58.0,x,-300.0,86));
            yard.message="Auction sedan purchased. Inspect it first.".into();}
        return;
    }
    if keys.just_pressed(KeyCode::KeyX){
        let payout=yard.metal*3+yard.engines as i32*125+yard.tyres as i32*24+yard.electronics as i32*42;
        if payout==0{yard.message="No salvage materials to sell. Strip a vehicle first.".into();}
        else{yard.cash+=payout;yard.metal=0;yard.engines=0;yard.tyres=0;yard.electronics=0;yard.message=format!("Materials sold for ${payout}.");}
        return;
    }
    let Some(id)=yard.selected else{return;};
    let mut msg=None;
    let(mut metal,mut engines,mut tyres,mut electronics,mut cash)=(0i32,0u32,0u32,0u32,0i32);
    if let Some((_,mut v,mut sprite,mut vis))=q.iter_mut().find(|(e,_,_,_)|*e==id){
        if keys.just_pressed(KeyCode::KeyE){
            v.inspected=true;msg=Some(format!("Inspection: {} is {}% condition. Estimated value ${}.",v.name,v.condition,v.value));
        }else if keys.just_pressed(KeyCode::KeyR){
            if v.stripped||v.crushed||v.sold{msg=Some("This vehicle has already been dismantled or removed.".into());}
            else if !v.inspected{msg=Some("Inspect first [E] before removing parts.".into());}
            else{v.stripped=true;v.condition=v.condition.saturating_sub(35);
                if let Some(a)=sprite.texture_atlas.as_mut(){a.index=v.wreck;}
                metal=if v.kind.contains("Truck"){150}else if v.kind=="Pickup"||v.kind=="SUV"{105}else{75};
                engines=1;tyres=if v.kind.contains("Truck"){6}else{4};electronics=1;
                msg=Some(format!("Stripped {}. Parts added to inventory.",v.name));}
        }else if keys.just_pressed(KeyCode::KeyF){
            if v.stripped||v.crushed||v.sold{msg=Some("This vehicle cannot be restored.".into());}
            else if v.condition>=90{msg=Some("This vehicle is already in good condition.".into());}
            else if yard.cash<300{msg=Some("Restoration costs $300.".into());}
            else{cash=-300;v.condition=v.condition.saturating_add(42).min(100);v.value+=650;v.inspected=true;
                if let Some(a)=sprite.texture_atlas.as_mut(){a.index=v.clean;}
                msg=Some(format!("Restored {}. Resale value increased.",v.name));}
        }else if keys.just_pressed(KeyCode::KeyV){
            if v.stripped||v.crushed||v.sold{msg=Some("Only intact vehicles can be sold whole.".into());}
            else if !v.inspected{msg=Some("Inspect first [E] before selling.".into());}
            else{let payout=v.value*i32::from(v.condition)/100;cash=payout;v.sold=true;*vis=Visibility::Hidden;
                msg=Some(format!("Sold {} whole for ${payout}.",v.name));}
        }else if keys.just_pressed(KeyCode::KeyC){
            if !v.stripped{msg=Some("Remove reusable parts first [R], then crush the shell.".into());}
            else if v.crushed{msg=Some("This vehicle has already been crushed.".into());}
            else{v.crushed=true;*vis=Visibility::Hidden;
                metal=if v.kind.contains("Truck"){260}else if v.kind=="Pickup"||v.kind=="SUV"{180}else{120};
                msg=Some(format!("Crushed {}. Shell recycled into scrap metal.",v.name));}
        }
    }
    yard.cash+=cash;yard.metal+=metal;yard.engines+=engines;yard.tyres+=tyres;yard.electronics+=electronics;
    if let Some(m)=msg{yard.message=m;}
}

fn update_hud(yard:Res<Yard>,vehicles:Query<(Entity,&Vehicle)>,mut labels:Query<(&mut Text,&Hud)>){
    let selected=yard.selected.and_then(|id|vehicles.iter().find(|(e,v)|*e==id&&!v.sold&&!v.crushed).map(|(_,v)|v));
    let live=vehicles.iter().filter(|(_,v)|!v.sold&&!v.crushed).count();
    let stripped=vehicles.iter().filter(|(_,v)|v.stripped&&!v.sold&&!v.crushed).count();
    for(mut text,hud)in &mut labels{match hud{
        Hud::Cash=>text.0=format!("${} | DAY 1",yard.cash),
        Hud::Inventory=>text.0=format!("Metal: {} kg\nEngines: {}\nTyres: {}\nElectronics: {}\n\nYard stock: {}\nStripped: {}",
            yard.metal,yard.engines,yard.tyres,yard.electronics,live,stripped),
        Hud::Inspector=>text.0=if let Some(v)=selected{
            format!("{}\n{}\n\nCondition: {}%\nEstimated value: ${}\nStatus: {}\n\n{}\n\nE Inspect\nR Remove reusable parts\nF Restore ($300)\nV Sell intact vehicle\nC Crush stripped shell\nX Sell stored materials\nB Buy auction vehicle",
                v.name,v.kind,v.condition,v.value,if v.stripped{"Stripped"}else if v.inspected{"Inspected"}else{"Awaiting inspection"},yard.message)
        }else{format!("No vehicle selected.\n\n{}\n\nClick a vehicle in the yard.",yard.message)},
    }}
}
fn highlight(yard:Res<Yard>,mut q:Query<(Entity,&mut Transform),With<Vehicle>>){
    for(id,mut t)in &mut q{t.scale=Vec3::splat(if Some(id)==yard.selected{1.12}else{1.0});}
}


#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start_game() {
    build_app();
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_game() {
    build_app();
}
