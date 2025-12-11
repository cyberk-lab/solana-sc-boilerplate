use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
  #[msg("Unauthorized permission")]
  UnauthorizedPermission,
  #[msg("Unauthorized admin permission")]
  UnauthorizedAdminPermission,
}