mod inventory {
    #[derive(Debug)]
    pub struct Item {
        pub name: String,
        pub quantity: u32,
    }
}

use inventory::Item;

trait LowStock {
    fn needs_restocking(&self) -> bool;
}

impl LowStock for Item {
    fn needs_restocking(&self) -> bool {
        self.quantity < 2
    }
}

fn low_stock(items: &[Item]) -> Vec<&Item> {
    items
        .iter()
        .filter(|item| item.needs_restocking())
        .collect()
}

fn main() {
    let items = vec![
        Item {
            name: String::from("notebook"),
            quantity: 1,
        },
        Item {
            name: String::from("pencil"),
            quantity: 12,
        },
        Item {
            name: String::from("marker"),
            quantity: 0,
        },
    ];

    let report = low_stock(&items);
    println!("{} items need restocking:", report.len());

    for item in report {
        println!("  - {}: {} left", item.name, item.quantity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_low_stock_items() {
        let items = vec![
            Item {
                name: String::from("one"),
                quantity: 1,
            },
            Item {
                name: String::from("many"),
                quantity: 5,
            },
        ];

        assert_eq!(low_stock(&items).len(), 1);
    }
}
