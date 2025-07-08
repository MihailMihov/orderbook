use orderbook::book::OrderBook;
use orderbook::model::{DepthUpdate, Order};
use rust_decimal_macros::dec;

#[test]
fn test_best_bid_and_ask() {
    let mut order_book = OrderBook::default();
    let update = DepthUpdate {
        first_update_id: 0,
        last_update_id: 0,
        bids: vec![
            Order(dec!(99_990.0), dec!(1.0)),
            Order(dec!(100_000.0), dec!(3.14)),
        ],
        asks: vec![
            Order(dec!(100_020.0), dec!(15.0)),
            Order(dec!(100_010.0), dec!(5.0)),
        ],
    };
    order_book.apply_update(&update);

    assert_eq!(
        order_book.best_bid().unwrap(),
        (&dec!(100_000.0), &dec!(3.14))
    );
    assert_eq!(
        order_book.best_ask().unwrap(),
        (&dec!(100_010.0), &dec!(5.0))
    );
}

#[test]
fn test_remove_level() {
    let mut order_book = OrderBook::default();
    let initial_update = DepthUpdate {
        first_update_id: 0,
        last_update_id: 0,
        bids: vec![Order(dec!(100_000.0), dec!(5.2))],
        asks: vec![],
    };
    order_book.apply_update(&initial_update);

    let remove_update = DepthUpdate {
        first_update_id: 0,
        last_update_id: 0,
        bids: vec![Order(dec!(100_000.0), dec!(0.0))],
        asks: vec![],
    };
    order_book.apply_update(&remove_update);

    assert!(order_book.bids.get(&dec!(100_000.0)).is_none());
}
