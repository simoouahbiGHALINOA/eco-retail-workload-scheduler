use eco_retail_workload_scheduler::{
    FulfillmentOrder, Inventory, OrderLine, plan_replenishment, schedule_fulfillment,
};

fn main() {
    let inventory = [Inventory {
        sku: "coffee-12oz".into(),
        on_hand: 8,
        reserved: 2,
        on_order: 1,
        average_daily_demand: 4,
        lead_time_days: 2,
        safety_stock: 3,
        active: true,
    }];
    let orders = [FulfillmentOrder {
        id: "web-1042".into(),
        promised_by_day: 2,
        priority: 5,
        lines: vec![OrderLine {
            sku: "coffee-12oz".into(),
            quantity: 3,
        }],
        active: true,
    }];

    match (
        plan_replenishment(&inventory),
        schedule_fulfillment(&inventory, &orders, 20),
    ) {
        (Ok(replenishment), Ok(fulfillment)) => {
            println!("Replenishment plan: {replenishment:?}");
            println!("Fulfillment plan: {fulfillment:?}");
        }
        (Err(error), _) => {
            eprintln!("replenishment planning failed: {error:?}");
            std::process::exit(1);
        }
        (_, Err(error)) => {
            eprintln!("fulfillment scheduling failed: {error:?}");
            std::process::exit(1);
        }
    }
}
