use crate::{
    auth::CurrentUser,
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
    Forbidden,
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

    /// An admin sees every order, a user only their own.
    pub async fn list(&self, user: &CurrentUser) -> Result<Vec<Order>, ServiceError> {
        let owner = (!user.is_admin()).then_some(user.sub.as_str());
        Ok(self.repo.all(owner).await?)
    }

    /// Someone else's order is reported as not found, to hide that it exists.
    pub async fn get(&self, id: Uuid, user: &CurrentUser) -> Result<Order, ServiceError> {
        self.repo
            .find(id)
            .await?
            .filter(|o| user.is_admin() || o.owner == user.sub)
            .ok_or(ServiceError::NotFound)
    }

    /// The owner comes from the token, never from the request body.
    pub async fn create(
        &self,
        input: CreateOrder,
        user: &CurrentUser,
    ) -> Result<Order, ServiceError> {
        let order = Order {
            id: Uuid::new_v4(),
            pizza: validate_pizza(&input.pizza)?,
            qty: validate_qty(input.qty)?,
            status: OrderStatus::Pending,
            created_at: Utc::now(),
            owner: user.sub.clone(),
        };

        self.repo.save(&order).await?;
        Ok(order)
    }

    /// Full replacement (PUT). `id`, `created_at` and `owner` stay server-managed.
    pub async fn replace(
        &self,
        id: Uuid,
        input: ReplaceOrder,
        user: &CurrentUser,
    ) -> Result<Order, ServiceError> {
        let mut order = self.get(id, user).await?;
        check_status_change(order.status, input.status, user)?;
        order.pizza = validate_pizza(&input.pizza)?;
        order.qty = validate_qty(input.qty)?;
        order.status = input.status;

        self.repo.save(&order).await?;
        Ok(order)
    }

    /// Partial update (PATCH): leaves missing fields untouched.
    pub async fn patch(
        &self,
        id: Uuid,
        input: PatchOrder,
        user: &CurrentUser,
    ) -> Result<Order, ServiceError> {
        let mut order = self.get(id, user).await?;
        if let Some(pizza) = input.pizza {
            order.pizza = validate_pizza(&pizza)?;
        }
        if let Some(qty) = input.qty {
            order.qty = validate_qty(qty)?;
        }
        if let Some(status) = input.status {
            check_status_change(order.status, status, user)?;
            order.status = status;
        }

        self.repo.save(&order).await?;
        Ok(order)
    }

    pub async fn delete(&self, id: Uuid, user: &CurrentUser) -> Result<(), ServiceError> {
        // NotFound if the order is not visible to this user.
        self.get(id, user).await?;
        if self.repo.delete(id).await? {
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }
}

/// Only an admin may move an order to another status.
fn check_status_change(
    current: OrderStatus,
    requested: OrderStatus,
    user: &CurrentUser,
) -> Result<(), ServiceError> {
    if requested != current && !user.is_admin() {
        return Err(ServiceError::Forbidden);
    }
    Ok(())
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
