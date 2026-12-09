use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    pub sku: String,
    pub on_hand: u32,
    pub reserved: u32,
    pub on_order: u32,
    pub average_daily_demand: u32,
    pub lead_time_days: u32,
    pub safety_stock: u32,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replenishment {
    pub sku: String,
    pub inventory_position: u64,
    pub reorder_point: u64,
    pub order_quantity: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderLine {
    pub sku: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FulfillmentOrder {
    pub id: String,
    pub promised_by_day: u32,
    pub priority: u32,
    pub lines: Vec<OrderLine>,
    pub active: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FulfillmentPlan {
    pub scheduled: Vec<String>,
    pub deferred: Vec<String>,
    pub allocated_units: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RetailError {
    EmptyId,
    DuplicateId,
    ReservedExceedsOnHand,
    EmptyOrder,
    ZeroQuantity,
    InvalidCapacity,
}

fn validate_inventory(inventory: &[Inventory]) -> Result<(), RetailError> {
    let mut seen = BTreeSet::new();
    for stock in inventory {
        if stock.sku.trim().is_empty() {
            return Err(RetailError::EmptyId);
        }
        if !seen.insert(stock.sku.as_str()) {
            return Err(RetailError::DuplicateId);
        }
        if stock.reserved > stock.on_hand {
            return Err(RetailError::ReservedExceedsOnHand);
        }
    }
    Ok(())
}

pub fn plan_replenishment(inventory: &[Inventory]) -> Result<Vec<Replenishment>, RetailError> {
    validate_inventory(inventory)?;

    let mut plans = Vec::new();
    for stock in inventory.iter().filter(|stock| stock.active) {
        let inventory_position =
            u64::from(stock.on_hand - stock.reserved) + u64::from(stock.on_order);
        let reorder_point = u64::from(stock.average_daily_demand) * u64::from(stock.lead_time_days)
            + u64::from(stock.safety_stock);
        let target_level = reorder_point + u64::from(stock.average_daily_demand);
        if inventory_position <= reorder_point && target_level > inventory_position {
            plans.push(Replenishment {
                sku: stock.sku.clone(),
                inventory_position,
                reorder_point,
                order_quantity: target_level - inventory_position,
            });
        }
    }
    plans.sort_by(|left, right| left.sku.cmp(&right.sku));
    Ok(plans)
}

pub fn schedule_fulfillment(
    inventory: &[Inventory],
    orders: &[FulfillmentOrder],
    unit_capacity: u64,
) -> Result<FulfillmentPlan, RetailError> {
    if unit_capacity == 0 {
        return Err(RetailError::InvalidCapacity);
    }
    validate_inventory(inventory)?;

    let mut available: BTreeMap<&str, u64> = inventory
        .iter()
        .filter(|stock| stock.active)
        .map(|stock| {
            (
                stock.sku.as_str(),
                u64::from(stock.on_hand - stock.reserved),
            )
        })
        .collect();
    let mut seen_orders = BTreeSet::new();
    for order in orders {
        if order.id.trim().is_empty() {
            return Err(RetailError::EmptyId);
        }
        if !seen_orders.insert(order.id.as_str()) {
            return Err(RetailError::DuplicateId);
        }
        if order.lines.is_empty() {
            return Err(RetailError::EmptyOrder);
        }
        if order.lines.iter().any(|line| line.sku.trim().is_empty()) {
            return Err(RetailError::EmptyId);
        }
        if order.lines.iter().any(|line| line.quantity == 0) {
            return Err(RetailError::ZeroQuantity);
        }
    }

    let mut ordered: Vec<&FulfillmentOrder> = orders.iter().filter(|order| order.active).collect();
    ordered.sort_by(|left, right| {
        left.promised_by_day
            .cmp(&right.promised_by_day)
            .then_with(|| right.priority.cmp(&left.priority))
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut scheduled = Vec::new();
    let mut deferred = Vec::new();
    let mut allocated_units = 0_u64;
    for order in ordered {
        let mut demand = BTreeMap::<&str, u64>::new();
        let mut order_units = 0_u64;
        for line in &order.lines {
            let quantity = u64::from(line.quantity);
            *demand.entry(line.sku.as_str()).or_default() += quantity;
            order_units += quantity;
        }

        let fits_capacity = order_units <= unit_capacity - allocated_units;
        let fits_inventory = demand.iter().all(|(sku, quantity)| {
            available
                .get(sku)
                .is_some_and(|remaining| remaining >= quantity)
        });
        if fits_capacity && fits_inventory {
            for (sku, quantity) in demand {
                *available
                    .get_mut(sku)
                    .expect("inventory was checked before allocation") -= quantity;
            }
            allocated_units += order_units;
            scheduled.push(order.id.clone());
        } else {
            deferred.push(order.id.clone());
        }
    }

    Ok(FulfillmentPlan {
        scheduled,
        deferred,
        allocated_units,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        FulfillmentOrder, Inventory, OrderLine, Replenishment, RetailError, plan_replenishment,
        schedule_fulfillment,
    };

    fn stock(sku: &str, on_hand: u32) -> Inventory {
        Inventory {
            sku: sku.into(),
            on_hand,
            reserved: 0,
            on_order: 0,
            average_daily_demand: 3,
            lead_time_days: 2,
            safety_stock: 2,
            active: true,
        }
    }

    fn order(id: &str, day: u32, priority: u32, sku: &str, quantity: u32) -> FulfillmentOrder {
        FulfillmentOrder {
            id: id.into(),
            promised_by_day: day,
            priority,
            lines: vec![OrderLine {
                sku: sku.into(),
                quantity,
            }],
            active: true,
        }
    }

    #[test]
    fn replenishment_accounts_for_reservations_inbound_and_safety_stock() {
        let mut low = stock("low", 10);
        low.reserved = 3;
        low.on_order = 1;
        let plans = plan_replenishment(&[stock("healthy", 30), low]).expect("valid inventory");
        assert_eq!(
            plans,
            vec![Replenishment {
                sku: "low".into(),
                inventory_position: 8,
                reorder_point: 8,
                order_quantity: 3,
            }]
        );
    }

    #[test]
    fn replenishment_is_deterministic_and_skips_inactive_and_zero_need() {
        let mut inactive = stock("inactive", 0);
        inactive.active = false;
        let mut covered = stock("covered", 0);
        covered.on_order = 100;
        assert!(
            plan_replenishment(&[inactive, covered])
                .expect("valid inventory")
                .is_empty()
        );
    }

    #[test]
    fn rejects_invalid_inventory_and_duplicate_skus() {
        assert_eq!(
            plan_replenishment(&[stock("same", 1), stock("same", 2)]),
            Err(RetailError::DuplicateId)
        );
        assert_eq!(
            plan_replenishment(&[stock("  ", 1)]),
            Err(RetailError::EmptyId)
        );
        let mut invalid = stock("sku", 1);
        invalid.reserved = 2;
        assert_eq!(
            plan_replenishment(&[invalid]),
            Err(RetailError::ReservedExceedsOnHand)
        );
    }

    #[test]
    fn fulfillment_is_due_date_priority_then_id_and_respects_stock_and_capacity() {
        let plan = schedule_fulfillment(
            &[stock("sku", 6)],
            &[
                order("later", 3, 99, "sku", 1),
                order("z-priority", 1, 2, "sku", 3),
                order("a-priority", 1, 2, "sku", 3),
            ],
            6,
        )
        .expect("valid orders");
        assert_eq!(plan.scheduled, vec!["a-priority", "z-priority"]);
        assert_eq!(plan.deferred, vec!["later"]);
        assert_eq!(plan.allocated_units, 6);
    }

    #[test]
    fn fulfillment_is_all_or_nothing_for_multiline_unknown_or_unavailable_orders() {
        let mut split = order("split", 1, 9, "known", 1);
        split.lines.push(OrderLine {
            sku: "missing".into(),
            quantity: 1,
        });
        let plan = schedule_fulfillment(&[stock("known", 1)], &[split], 10)
            .expect("unknown stock is deferred");
        assert!(plan.scheduled.is_empty());
        assert_eq!(plan.deferred, vec!["split"]);
        assert_eq!(plan.allocated_units, 0);

        let mut inactive_stock = stock("inactive", 5);
        inactive_stock.active = false;
        let plan = schedule_fulfillment(
            &[inactive_stock],
            &[order("inactive-item", 1, 1, "inactive", 1)],
            10,
        )
        .expect("inactive stock is not fulfillable");
        assert_eq!(plan.deferred, vec!["inactive-item"]);
    }

    #[test]
    fn rejects_malformed_orders_and_zero_capacity() {
        assert_eq!(
            schedule_fulfillment(&[], &[], 0).unwrap_err(),
            RetailError::InvalidCapacity
        );
        assert_eq!(
            schedule_fulfillment(&[], &[order("empty", 1, 1, "sku", 0)], 1).unwrap_err(),
            RetailError::ZeroQuantity
        );
        assert_eq!(
            schedule_fulfillment(
                &[],
                &[FulfillmentOrder {
                    id: "empty".into(),
                    promised_by_day: 1,
                    priority: 1,
                    lines: Vec::new(),
                    active: true,
                }],
                1
            )
            .unwrap_err(),
            RetailError::EmptyOrder
        );
        assert_eq!(
            schedule_fulfillment(
                &[],
                &[order("same", 1, 1, "sku", 1), order("same", 2, 1, "sku", 1)],
                2
            )
            .unwrap_err(),
            RetailError::DuplicateId
        );
    }
}
