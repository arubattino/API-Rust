use uuid::Uuid;

use crate::errors::ApiError;

// Helper function to parse a UUID or return ApiError::InvalidUuid
pub fn parse_uuid(uuid_str: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(uuid_str).map_err(|_| ApiError::InvalidUuid)
}
