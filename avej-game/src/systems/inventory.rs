#![allow(dead_code)]
use crate::components::{Inventory, Item, Player};
use bevy::prelude::*;

/// 인벤토리 액션 (열거형)
#[derive(Debug, Clone)]
pub enum InventoryAction {
    AddItem(Item),
    RemoveItem(u32),
    UseItem(u32),
    Clear,
}

/// 인벤토리 액션 큐 (이벤트 대체 리소스)
#[derive(Resource, Default, Debug)]
pub struct InventoryActionQueue {
    pub queue: Vec<InventoryAction>,
}

impl InventoryActionQueue {
    pub fn push(&mut self, action: InventoryAction) {
        self.queue.push(action);
    }
}

/// 인벤토리 관리 시스템
pub fn inventory_system(
    mut action_queue: ResMut<InventoryActionQueue>,
    mut query: Query<&mut Inventory, With<Player>>,
) {
    for action in action_queue.queue.drain(..) {
        // 플레이어 인벤토리 가져오기 (싱글 플레이어)
        if let Some(mut inventory) = query.iter_mut().next() {
            match action {
                InventoryAction::AddItem(item) => {
                    inventory.add_item(item);
                    eprintln!(
                        "[Inventory] 아이템 획득: ID={}, AUX1={}, AUX2={}",
                        item.item_id, item.aux1, item.aux2
                    );
                }
                InventoryAction::RemoveItem(item_id) => {
                    if let Some(index) = inventory.items.iter().position(|i| i.item_id == item_id) {
                        let removed = inventory.remove_item(index);
                        eprintln!(
                            "[Inventory] 아이템 제거: {:?} (남은 수량: {})",
                            removed.map(|i| i.item_id),
                            inventory.items.len()
                        );
                    } else {
                        eprintln!(
                            "[Inventory] 아이템 제거 실패: 소지하지 않음 (ID={})",
                            item_id
                        );
                    }
                }
                InventoryAction::UseItem(item_id) => {
                    if inventory.has_item(item_id) {
                        eprintln!("[Inventory] 아이템 사용 시도: ID={}", item_id);

                        // 아이템별 효과 구현
                        match item_id {
                            2 => {
                                // 치유 물약 (예시)
                                eprintln!("  > 치유 물약을 사용하여 체력을 회복했습니다!");
                                // 소모성 아이템이므로 제거
                                if let Some(index) =
                                    inventory.items.iter().position(|i| i.item_id == item_id)
                                {
                                    inventory.remove_item(index);
                                    eprintln!("  > 물약이 소모되었습니다.");
                                }
                            }
                            1 => {
                                // 낡은 열쇠
                                eprintln!(
                                    "  > 낡은 열쇠를 확인했습니다. 문을 열 때 자동으로 사용됩니다."
                                );
                            }
                            _ => {
                                eprintln!("  > 아무 일도 일어나지 않았습니다.");
                            }
                        }
                    } else {
                        eprintln!(
                            "[Inventory] 아이템 사용 실패: 소지하지 않음 (ID={})",
                            item_id
                        );
                    }
                }
                InventoryAction::Clear => {
                    inventory.items.clear();
                    eprintln!("[Inventory] 인벤토리 비움");
                }
            }
        }
    }
}
