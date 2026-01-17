use std::sync::Arc;
use dashmap::DashMap;
use uuid::Uuid;

use crate::errors::ApiError;
use crate::models::User;
use crate::models::{UpdateUser};

#[derive(Clone)]
pub struct UserRepository {
    db: Arc<DashMap<Uuid, User>>,
}

impl UserRepository {
    pub fn new(db: Arc<DashMap<Uuid, User>>) -> Self {
        Self { db }
    }

    pub async fn create_user(&self, user: User) -> Result<(), ApiError> {
        if self.db.contains_key(&user.id) {
            return Err(ApiError::ValidationError("User already exists".into()));
        }
        self.db.insert(user.id, user);
        Ok(())
    }

    pub async fn get_user(&self, user_id: Uuid) -> Result<User, ApiError> {
        match self.db.get(&user_id) {
            Some(user_ref) => Ok(user_ref.clone()),
            None => Err(ApiError::NotFound),
        }
    }

    pub async fn update_user(&self, user_id: Uuid, update: UpdateUser) -> Result<User, ApiError> {
        if let Some(mut user_ref) = self.db.get_mut(&user_id) {
            if let Some(name) = update.name {
                user_ref.name = name;
            }
            if let Some(email) = update.email {
                user_ref.email = email;
            }
            if let Some(age) = update.age {
                user_ref.age = age;
            }
            return Ok(user_ref.clone());
        }
        Err(ApiError::NotFound)
    }

    pub async fn delete_user(&self, user_id: Uuid) -> Result<(), ApiError> {
        self.db
            .remove(&user_id)
            .map(|_| ())
            .ok_or(ApiError::NotFound)
    }

    pub async fn list_users(&self) -> Result<Vec<User>, ApiError> {
        let mut users = Vec::new();
        // Concurrent Iteration in DashMap
        self.db.iter().for_each(|entry| {
            users.push(entry.clone());
        });
        Ok(users)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use dashmap::DashMap;
    use std::sync::Arc;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_create_user() {
        let db = Arc::new(DashMap::new());
        let repo = UserRepository::new(db);

        // Create a user
        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            name: "Juan".to_string(),
            email: "juan@example.com".to_string(),
            age: 30,
        };

        // We insert the user into the repo
        let result = repo.create_user(user.clone()).await;
        assert!(result.is_ok(), "Error al crear el usuario");

        // We try to create it again (it should fail)
        let result_2 = repo.create_user(user.clone()).await;
        assert!(result_2.is_err(), "Debería dar error al crear un usuario duplicado");
    }

    #[tokio::test]
    async fn test_get_user() {
        let db = Arc::new(DashMap::new());
        let repo = UserRepository::new(db);

        // Insert a user
        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            name: "Pedro".to_string(),
            email: "pedro@example.com".to_string(),
            age: 25,
        };
        repo.create_user(user.clone()).await.unwrap();

        // Get it back
        let fetched_user = repo.get_user(user_id).await.unwrap();
        assert_eq!(fetched_user.id, user_id);
        assert_eq!(fetched_user.name, "Pedro");
        assert_eq!(fetched_user.email, "pedro@example.com");
        assert_eq!(fetched_user.age, 25);

        // Trying to get non-existent user
        let random_id = Uuid::new_v4();
        let result = repo.get_user(random_id).await;
        assert!(result.is_err(), "Debería fallar al buscar un ID que no existe");
    }

    #[tokio::test]
    async fn test_delete_user() {
        let db = Arc::new(DashMap::new());
        let repo = UserRepository::new(db);

        // Insert and delete
        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            name: "Ana".to_string(),
            email: "ana@example.com".to_string(),
            age: 40,
        };
        repo.create_user(user.clone()).await.unwrap();

        let del_result = repo.delete_user(user_id).await;
        assert!(del_result.is_ok(), "Error al eliminar usuario");

        // Make sure it is not
        let get_result = repo.get_user(user_id).await;
        assert!(get_result.is_err(), "El usuario ya no debería existir");

        // Deleting it again should fail
        let del_again = repo.delete_user(user_id).await;
        assert!(del_again.is_err(), "Debería fallar al eliminar un usuario inexistente");
    }

    #[tokio::test]
    async fn test_update_user() {
        let db = Arc::new(DashMap::new());
        let repo = UserRepository::new(db);

        // Insert a user
        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            name: "Maria".to_string(),
            email: "maria@example.com".to_string(),
            age: 20,
        };
        repo.create_user(user.clone()).await.unwrap();

        // Partially update
        let update_data = UpdateUser {
            name: Some("Maria Updated".to_string()),
            email: None,
            age: Some(21),
        };
        let updated_user = repo.update_user(user_id, update_data).await.unwrap();

        // Verify that the changes are applied
        assert_eq!(updated_user.name, "Maria Updated");
        assert_eq!(updated_user.email, "maria@example.com"); // No cambió
        assert_eq!(updated_user.age, 21);
    }

    #[tokio::test]
    async fn test_list_users() {
        let db = Arc::new(DashMap::new());
        let repo = UserRepository::new(db);

        // Insert multiple users
        for i in 0..5 {
            let user = User {
                id: Uuid::new_v4(),
                name: format!("User{}", i),
                email: format!("user{}@example.com", i),
                age: i + 20,
            };
            repo.create_user(user).await.unwrap();
        }

        // List all
        let user_list = repo.list_users().await.unwrap();
        assert_eq!(user_list.len(), 5, "Debería haber 5 usuarios en la lista");
    }
}