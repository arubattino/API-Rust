use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// Represents a user in the database.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub age: u8,
}

// To create a user (POST /users)
#[derive(Debug, Deserialize, Validate)]
pub struct CreateUser {
    #[validate(length(min = 1, max = 100, message = "Name must be between 1 and 100 characters"))]
    pub name: String,

    #[validate(email(message = "Invalid email format"))]
    #[validate(length(max = 255, message = "Email too long"))]
    pub email: String,

    #[validate(range(min = 0, max = 120, message = "Age must be between 0 and 120"))]
    pub age: u8,
}

// To update a user (PUT /users/:id)
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUser {
    #[validate(length(min = 1, message = "Name cannot be empty"))]
    pub name: Option<String>,

    #[validate(email(message = "Invalid email format"))]
    pub email: Option<String>,

    #[validate(range(min = 0, max = 120, message = "Age must be between 0 and 120"))]
    pub age: Option<u8>,
}

// APP
use crate::repository::UserRepository;

#[derive(Clone)]
pub struct AppState {
    pub repo: UserRepository,
}
