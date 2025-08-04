use dojo_types::primitive::Primitive;
use dojo_types::schema::{Struct, Ty};
use serde::{Deserialize, Serialize};
use starknet::core::types::Felt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameStatus {
    Active,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moonrocks {
    pub player: Felt,
    pub amount: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub player: Felt,
    pub game_id: u32,
    pub health: u8,
    pub points: u32,
    pub status: GameStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameCounter {
    pub player: Felt,
    pub count: u32,
}

#[derive(Debug)]
pub enum ConversionError {
    UnknownModelType(String),
    MissingField(String),
    InvalidFieldType(String),
    ConversionFailed(String),
}

#[derive(Debug, Clone)]
pub enum DojoModel {
    Moonrocks(Moonrocks),
    Game(Game),
    GameCounter(GameCounter),
}

pub fn convert_dojo_struct(dojo_struct: &Struct) -> Result<DojoModel, ConversionError> {
    match dojo_struct.name.as_str() {
        "di-Moonrocks" => {
            let moonrocks = Moonrocks::from_dojo_struct(dojo_struct)?;
            Ok(DojoModel::Moonrocks(moonrocks))
        }
        "di-Game" => {
            let game = Game::from_dojo_struct(dojo_struct)?;
            Ok(DojoModel::Game(game))
        }
        "di-GameCounter" => {
            let game_counter = GameCounter::from_dojo_struct(dojo_struct)?;
            Ok(DojoModel::GameCounter(game_counter))
        }
        _ => Err(ConversionError::UnknownModelType(dojo_struct.name.clone())),
    }
}

fn get_field_value<T>(
    dojo_struct: &Struct,
    field_name: &str,
    converter: fn(&Ty) -> Result<T, ConversionError>,
) -> Result<T, ConversionError> {
    let member = dojo_struct
        .children
        .iter()
        .find(|member| member.name == field_name)
        .ok_or_else(|| ConversionError::MissingField(field_name.to_string()))?;

    converter(&member.ty)
}

fn felt_from_ty(ty: &Ty) -> Result<Felt, ConversionError> {
    match ty {
        Ty::Primitive(Primitive::ContractAddress(Some(felt))) => Ok(*felt),
        Ty::Primitive(Primitive::ContractAddress(None)) => Err(ConversionError::InvalidFieldType(
            "ContractAddress is None".to_string(),
        )),
        _ => Err(ConversionError::InvalidFieldType(format!(
            "Expected ContractAddress, got {:?}",
            ty
        ))),
    }
}

fn u32_from_ty(ty: &Ty) -> Result<u32, ConversionError> {
    match ty {
        Ty::Primitive(Primitive::U32(Some(value))) => Ok(*value),
        Ty::Primitive(Primitive::U32(None)) => {
            Err(ConversionError::InvalidFieldType("U32 is None".to_string()))
        }
        _ => Err(ConversionError::InvalidFieldType(format!(
            "Expected U32, got {:?}",
            ty
        ))),
    }
}

fn u8_from_ty(ty: &Ty) -> Result<u8, ConversionError> {
    match ty {
        Ty::Primitive(Primitive::U8(Some(value))) => Ok(*value),
        Ty::Primitive(Primitive::U8(None)) => {
            Err(ConversionError::InvalidFieldType("U8 is None".to_string()))
        }
        _ => Err(ConversionError::InvalidFieldType(format!(
            "Expected U8, got {:?}",
            ty
        ))),
    }
}

fn game_status_from_ty(ty: &Ty) -> Result<GameStatus, ConversionError> {
    match ty {
        Ty::Enum(enum_data) => {
            if enum_data.name != "GameStatus" {
                return Err(ConversionError::InvalidFieldType(format!(
                    "Expected GameStatus enum, got {}",
                    enum_data.name
                )));
            }

            let option = enum_data.option().map_err(|_| {
                ConversionError::InvalidFieldType("Enum option not set".to_string())
            })?;

            match option.name.as_str() {
                "Active" => Ok(GameStatus::Active),
                "Completed" => Ok(GameStatus::Completed),
                _ => Err(ConversionError::InvalidFieldType(format!(
                    "Unknown GameStatus variant: {}",
                    option.name
                ))),
            }
        }
        _ => Err(ConversionError::InvalidFieldType(format!(
            "Expected Enum, got {:?}",
            ty
        ))),
    }
}

impl Moonrocks {
    pub fn from_dojo_struct(dojo_struct: &Struct) -> Result<Self, ConversionError> {
        Ok(Moonrocks {
            player: get_field_value(dojo_struct, "player", felt_from_ty)?,
            amount: get_field_value(dojo_struct, "amount", u32_from_ty)?,
        })
    }
}

impl Game {
    pub fn from_dojo_struct(dojo_struct: &Struct) -> Result<Self, ConversionError> {
        Ok(Game {
            player: get_field_value(dojo_struct, "player", felt_from_ty)?,
            game_id: get_field_value(dojo_struct, "game_id", u32_from_ty)?,
            health: get_field_value(dojo_struct, "health", u8_from_ty)?,
            points: get_field_value(dojo_struct, "points", u32_from_ty)?,
            status: get_field_value(dojo_struct, "status", game_status_from_ty)?,
        })
    }
}

impl GameCounter {
    pub fn from_dojo_struct(dojo_struct: &Struct) -> Result<Self, ConversionError> {
        Ok(GameCounter {
            player: get_field_value(dojo_struct, "player", felt_from_ty)?,
            count: get_field_value(dojo_struct, "count", u32_from_ty)?,
        })
    }
}