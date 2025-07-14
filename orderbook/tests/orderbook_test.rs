use orderbook::book::OrderBook;
use orderbook::btree::BTreeBook;
use orderbook::vec::VecBook;
use orderbook::vec_linear::VecLinearBook;
use rust_decimal_macros::dec;
use types::{
    Level, LevelView,
    book::{DepthSnapshot, DepthUpdate},
};

fn create_test_snapshot() -> DepthSnapshot {
    DepthSnapshot {
        bids: vec![
            Level {
                price: dec!(100),
                quantity: dec!(10),
            },
            Level {
                price: dec!(99),
                quantity: dec!(5),
            },
            Level {
                price: dec!(98),
                quantity: dec!(2),
            },
        ],
        asks: vec![
            Level {
                price: dec!(101),
                quantity: dec!(12),
            },
            Level {
                price: dec!(102),
                quantity: dec!(6),
            },
            Level {
                price: dec!(103),
                quantity: dec!(3),
            },
        ],
    }
}

fn test_from_snapshot<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let book = B::from_snapshot(snapshot);

    let best_bid = book.best_bid().unwrap();
    let best_ask = book.best_ask().unwrap();

    assert_eq!(best_bid.get_price(), dec!(100));
    assert_eq!(best_bid.get_quantity(), dec!(10));

    assert_eq!(best_ask.get_price(), dec!(101));
    assert_eq!(best_ask.get_quantity(), dec!(12));
}

fn test_apply_update<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let mut book = B::from_snapshot(snapshot);

    let update = DepthUpdate {
        bids: vec![Level {
            price: dec!(99),
            quantity: dec!(8),
        }],
        asks: vec![Level {
            price: dec!(104),
            quantity: dec!(20),
        }],
    };

    book.apply_update(update);

    let updated_bid = book.get_bid_level(dec!(99)).unwrap();
    let new_ask = book.get_ask_level(dec!(104)).unwrap();

    assert_eq!(updated_bid.get_quantity(), dec!(8));
    assert_eq!(new_ask.get_quantity(), dec!(20));
}

fn test_insert_best_bid<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let mut book = B::from_snapshot(snapshot);

    let update = DepthUpdate {
        bids: vec![Level {
            price: dec!(100.5),
            quantity: dec!(25),
        }],
        asks: vec![],
    };

    book.apply_update(update);

    let best_bid = book.best_bid().unwrap();

    assert_eq!(best_bid.get_price(), dec!(100.5));
    assert_eq!(best_bid.get_quantity(), dec!(25));
}

fn test_insert_best_ask<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let mut book = B::from_snapshot(snapshot);

    let update = DepthUpdate {
        bids: vec![],
        asks: vec![Level {
            price: dec!(100.5),
            quantity: dec!(30),
        }],
    };

    book.apply_update(update);

    let best_ask = book.best_ask().unwrap();

    assert_eq!(best_ask.get_price(), dec!(100.5));
    assert_eq!(best_ask.get_quantity(), dec!(30));
}

fn test_clear_best_bid<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let mut book = B::from_snapshot(snapshot);

    let update = DepthUpdate {
        bids: vec![Level {
            price: dec!(100),
            quantity: dec!(0),
        }],
        asks: vec![],
    };

    book.apply_update(update);

    let best_bid = book.best_bid().unwrap();

    assert_eq!(best_bid.get_price(), dec!(99));
    assert_eq!(best_bid.get_quantity(), dec!(5));
}

fn test_clear_best_ask<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let mut book = B::from_snapshot(snapshot);

    let update = DepthUpdate {
        bids: vec![],
        asks: vec![Level {
            price: dec!(101),
            quantity: dec!(0),
        }],
    };

    book.apply_update(update);

    let best_ask = book.best_ask().unwrap();

    assert_eq!(best_ask.get_price(), dec!(102));
    assert_eq!(best_ask.get_quantity(), dec!(6));
}

fn test_get_best_bid<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let book = B::from_snapshot(snapshot);
    let best_bid = book.best_bid().unwrap();

    assert_eq!(best_bid.get_price(), dec!(100));
}

fn test_get_best_ask<B: OrderBook>() {
    let snapshot = create_test_snapshot();
    let book = B::from_snapshot(snapshot);
    let best_ask = book.best_ask().unwrap();

    assert_eq!(best_ask.get_price(), dec!(101));
}

fn test_empty_book<B: OrderBook>() {
    let snapshot = DepthSnapshot {
        bids: vec![],
        asks: vec![],
    };
    let book = B::from_snapshot(snapshot);

    assert!(book.best_bid().is_none());
    assert!(book.best_ask().is_none());
}

#[cfg(test)]
mod btree_book_tests {
    use super::*;

    #[test]
    fn from_snapshot() {
        test_from_snapshot::<BTreeBook>();
    }
    #[test]
    fn apply_update() {
        test_apply_update::<BTreeBook>();
    }
    #[test]
    fn insert_best_bid() {
        test_insert_best_bid::<BTreeBook>();
    }
    #[test]
    fn insert_best_ask() {
        test_insert_best_ask::<BTreeBook>();
    }
    #[test]
    fn clear_best_bid() {
        test_clear_best_bid::<BTreeBook>();
    }
    #[test]
    fn clear_best_ask() {
        test_clear_best_ask::<BTreeBook>();
    }
    #[test]
    fn get_best_bid() {
        test_get_best_bid::<BTreeBook>();
    }
    #[test]
    fn get_best_ask() {
        test_get_best_ask::<BTreeBook>();
    }
    #[test]
    fn empty_book() {
        test_empty_book::<BTreeBook>();
    }
}

#[cfg(test)]
mod vec_book_tests {
    use super::*;

    #[test]
    fn from_snapshot() {
        test_from_snapshot::<VecBook>();
    }
    #[test]
    fn apply_update() {
        test_apply_update::<VecBook>();
    }
    #[test]
    fn insert_best_bid() {
        test_insert_best_bid::<VecBook>();
    }
    #[test]
    fn insert_best_ask() {
        test_insert_best_ask::<VecBook>();
    }
    #[test]
    fn clear_best_bid() {
        test_clear_best_bid::<VecBook>();
    }
    #[test]
    fn clear_best_ask() {
        test_clear_best_ask::<VecBook>();
    }
    #[test]
    fn get_best_bid() {
        test_get_best_bid::<VecBook>();
    }
    #[test]
    fn get_best_ask() {
        test_get_best_ask::<VecBook>();
    }
    #[test]
    fn empty_book() {
        test_empty_book::<VecBook>();
    }
}

#[cfg(test)]
mod vec_linear_book_tests {
    use super::*;

    #[test]
    fn from_snapshot() {
        test_from_snapshot::<VecLinearBook>();
    }
    #[test]
    fn apply_update() {
        test_apply_update::<VecLinearBook>();
    }
    #[test]
    fn insert_best_bid() {
        test_insert_best_bid::<VecLinearBook>();
    }
    #[test]
    fn insert_best_ask() {
        test_insert_best_ask::<VecLinearBook>();
    }
    #[test]
    fn clear_best_bid() {
        test_clear_best_bid::<VecLinearBook>();
    }
    #[test]
    fn clear_best_ask() {
        test_clear_best_ask::<VecLinearBook>();
    }
    #[test]
    fn get_best_bid() {
        test_get_best_bid::<VecLinearBook>();
    }
    #[test]
    fn get_best_ask() {
        test_get_best_ask::<VecLinearBook>();
    }
    #[test]
    fn empty_book() {
        test_empty_book::<VecLinearBook>();
    }
}
