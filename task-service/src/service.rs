use crate::{
    models::{CreateOrder, Order, OrderStatus, PatchOrder, ReplaceOrder},
    repository::OrderRepo,
};
use chrono::Utc;
use uuid::Uuid;

const MIN_QTY: u32 = 1;
const MAX_QTY: u32 = 20;

#[derive(Debug)]
pub enum ServiceError {
    NotFound,
    EmptyPizza,
    InvalidQuantity,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for ServiceError {
    fn from(e: sqlx::Error) -> Self {
        ServiceError::Db(e)
    }
}

#[derive(Clone)]
pub struct OrderService {
    repo: OrderRepo,
}

impl OrderService {
    pub fn new(repo: OrderRepo) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Order>, ServiceError> {
        Ok(self.repo.all().await?)
    }

    pub async fn get(&self, id: Uuid) -> Result<Order, ServiceError> {
        self.repo.find(id).await?.ok_or(ServiceError::NotFound)
    }

    pub async fn create(&self, input: CreateOrder) -> Result<Order, ServiceError> {
        let order = Order {
            id: Uuid::new_v4(),
            pizza: validate_pizza(&input.pizza)?,
            qty: validate_qty(input.qty)?,
            status: OrderStatus::Pending,
            created_at: Utc::now(),
        };

        self.repo.save(&order).await?;
        Ok(order)
    }

    /// Full replacement (PUT). `id` and `created_at` stay server-managed.
    pub async fn replace(&self, id: Uuid, input: ReplaceOrder) -> Result<Order, ServiceError> {
        let mut order = self.get(id).await?;
        order.pizza = validate_pizza(&input.pizza)?;
        order.qty = validate_qty(input.qty)?;
        order.status = input.status;

        self.repo.save(&order).await?;
        Ok(order)
    }

    /// Partial update (PATCH): leaves missing fields untouched.
    pub async fn patch(&self, id: Uuid, input: PatchOrder) -> Result<Order, ServiceError> {
        let mut order = self.get(id).await?;
        if let Some(pizza) = input.pizza {
            order.pizza = validate_pizza(&pizza)?;
        }
        if let Some(qty) = input.qty {
            order.qty = validate_qty(qty)?;
        }
        if let Some(status) = input.status {
            order.status = status;
        }

        self.repo.save(&order).await?;
        Ok(order)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), ServiceError> {
        if self.repo.delete(id).await? {
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }
}

fn validate_pizza(pizza: &str) -> Result<String, ServiceError> {
    let pizza = pizza.trim();
    if pizza.is_empty() {
        return Err(ServiceError::EmptyPizza);
    }
    Ok(pizza.to_lowercase())
}

fn validate_qty(qty: u32) -> Result<u32, ServiceError> {
    if !(MIN_QTY..=MAX_QTY).contains(&qty) {
        return Err(ServiceError::InvalidQuantity);
    }
    Ok(qty)
}
