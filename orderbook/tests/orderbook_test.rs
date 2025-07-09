use orderbook::btree::BTreeBook;
use rust_decimal_macros::dec;
use types::{Level, Price, book::DepthUpdate};

#[test]
fn test_best_bid_and_ask() {
    let mut order_book = BTreeBook::new();
    let update = DepthUpdate {
        bids: vec![
            Level {
                price: dec!(99_990.0),
                quantity: dec!(1.0),
            },
            Level {
                price: dec!(100_000.0),
                quantity: dec!(3.14),
            },
        ],
        asks: vec![
            Level {
                price: dec!(100_020.0),
                quantity: dec!(15.0),
            },
            Level {
                price: dec!(100_010.0),
                quantity: dec!(5.0),
            },
        ],
    };
    order_book.apply_update(update.clone());

    assert_eq!(order_book.best_bid().unwrap(), &update.bids[1]);
    assert_eq!(order_book.best_ask().unwrap(), &update.asks[1]);
}

#[test]
fn test_remove_level() {
    let mut order_book = BTreeBook::new();
    let initial_update = DepthUpdate {
        bids: vec![Level {
            price: dec!(100_000.0),
            quantity: dec!(5.2),
        }],
        asks: vec![],
    };
    order_book.apply_update(initial_update);

    let remove_update = DepthUpdate {
        bids: vec![Level {
            price: dec!(100_000.0),
            quantity: dec!(0.0),
        }],
        asks: vec![],
    };
    order_book.apply_update(remove_update);

    assert!(order_book.get_bid_level(&dec!(100_000.0)).is_none());
}
