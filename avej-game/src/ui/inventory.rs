use bevy::prelude::*;
use crate::components::{Inventory, Player};
use crate::resources::ItemRegistry;

/// 인벤토리 UI 루트 컴포넌트
#[derive(Component)]
pub struct InventoryUiRoot;

/// 인벤토리 UI 시스템
/// I 키를 누르면 인벤토리 UI를 토글합니다.
pub fn inventory_ui_system(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query_ui: Query<Entity, With<InventoryUiRoot>>,
    player_query: Query<&Inventory, With<Player>>,
    item_registry: Res<ItemRegistry>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyI) {
        if let Some(entity) = query_ui.iter().next() {
            // 이미 열려있으면 닫기
            commands.entity(entity).despawn();
            eprintln!("[UI] 인벤토리 닫음");
        } else {
            // 없으면 열기
            spawn_inventory_ui(&mut commands, &player_query, &item_registry);
            eprintln!("[UI] 인벤토리 열음");
        }
    }
}

fn spawn_inventory_ui(
    commands: &mut Commands,
    player_query: &Query<&Inventory, With<Player>>,
    item_registry: &ItemRegistry,
) {
    let inventory = player_query.iter().next();
    
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.0),
                top: Val::Px(20.0),
                width: Val::Px(250.0),
                padding: UiRect::all(Val::Px(15.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            // BorderRadius 제거 (호환성 문제 방지)
            InventoryUiRoot,
        ))
        .with_children(|parent| {
            // 제목
            parent.spawn((
                Text::new("인벤토리"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            
            // 구분선
            parent.spawn((
                Node {
                    height: Val::Px(2.0),
                    width: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));

            // 아이템 목록
            if let Some(inv) = inventory {
                if inv.items.is_empty() {
                    parent.spawn((
                        Text::new("비어 있음"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.7, 0.7, 0.7)),
                    ));
                } else {
                    for item in &inv.items {
                        let name = item_registry.get_name(item.item_id);
                        parent.spawn((
                            Text::new(format!("- {}", name)),
                            TextFont {
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        
                        parent.spawn((
                            Text::new(format!("  {}", item_registry.get_description(item.item_id))),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.7, 0.7, 0.7)),
                        ));
                    }
                }
            } else {
                 parent.spawn((
                    Text::new("플레이어 데이터 없음"),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.0, 0.0)),
                ));
            }
            
            // 닫기 도움말
            parent.spawn((
                Node {
                    margin: UiRect::top(Val::Px(10.0)),
                    ..default()
                },
                Text::new("[I] 닫기"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 1.0)),
            ));
        });
}
