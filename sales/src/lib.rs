#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}

impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt: Vec<f32>,
}

impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: vec![],
            receipt: vec![],
        }
    }

    pub fn insert_item(&mut self, s: &Store, ele: String) {
        if let Some(p) = s.products.iter().find(|(name, _)| name == &ele) {
            self.items.push(p.clone());
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let mut prices: Vec<f32> = self.items.iter().map(|(_, p)| *p).collect();
        prices.sort_by(|a, b| a.total_cmp(b));

        let discount: f32 = prices.iter().take(prices.len() / 3).sum();
        let total: f32 = prices.iter().sum();
        let ratio = (total - discount) / total;

        self.receipt = prices
            .iter()
            .map(|p| (p * ratio * 100.0).round() / 100.0)
            .collect();

        self.receipt.clone()
    }
}