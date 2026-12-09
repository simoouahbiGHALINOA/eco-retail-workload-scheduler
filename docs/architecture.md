# Retail planning architecture

## Inventory replenishment

`Inventory` is a supplied snapshot in whole units. Reserved units are subtracted from on-hand stock, while inbound units are added to form the inventory position:

`position = on_hand - reserved + on_order`

For active SKUs, the reorder point is `average_daily_demand × lead_time_days + safety_stock`. When position is at or below that point, the plan raises inventory to one additional average day of demand above the reorder point. All intermediate totals use `u64`; duplicate or blank SKUs and reservations greater than on-hand stock are rejected. Results are ordered by SKU.

## Fulfillment

`schedule_fulfillment` receives an inventory snapshot, orders, and a positive unit-capacity budget. Active orders are considered by earliest promise day, highest priority, then lexical order ID. An order is scheduled whole only when all line items can be fulfilled from active SKUs' unreserved on-hand units and its complete unit count fits the remaining capacity. Unknown or inactive SKUs, unavailable stock, and over-capacity orders are deferred without consuming resources. Inactive orders are validated but omitted from the plan.

## Boundaries

The crate is a pure, deterministic planning library. It does not mutate inventory, persist plans, partially allocate orders, infer demand, or access external systems. Callers remain responsible for applying a plan atomically and reconciling fresh inventory.
