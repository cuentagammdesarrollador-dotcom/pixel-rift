use thiserror::Error;

#[derive(Error, Debug)]
pub enum EngineError {
    #[error("Physics error: {0}")]
    Physics(String),
    #[error("ECS error: {0}")]
    Ecs(String),
    #[error("Asset loading error: {0}")]
    Asset(String),
}

pub type Result<T> = std::result::Result<T, EngineError>;
