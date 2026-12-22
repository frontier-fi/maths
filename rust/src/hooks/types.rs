//! Hook types and state definitions

use crate::common::types::SwapKind;
use alloy_primitives::U256;
use std::any::Any;

/// Trait for custom hook state objects passed to `Vault` and `HookBase` callbacks.
///
/// Implement this trait on your hook's state struct and downcast inside hook
/// callbacks via [`downcast_ref`](dyn HookState::downcast_ref).
pub trait HookState: Any + Send + Sync {
    /// Get the hook type name
    fn hook_type(&self) -> &str;
}

impl dyn HookState + '_ {
    /// Attempt to downcast this hook state to a concrete type `T`.
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        (self as &dyn Any).downcast_ref::<T>()
    }
}

/// Parameters for after swap hook
#[derive(Debug, Clone)]
pub struct AfterSwapParams {
    pub kind: SwapKind,
    pub token_in: String,  // IERC20 address
    pub token_out: String, // IERC20 address
    pub amount_in_scaled_18: U256,
    pub amount_out_scaled_18: U256,
    pub token_in_balance_scaled_18: U256,
    pub token_out_balance_scaled_18: U256,
    pub amount_calculated_scaled_18: U256,
    pub amount_calculated_raw: U256,
}

/// Result of dynamic swap fee computation
#[derive(Debug, Clone)]
pub struct DynamicSwapFeeResult {
    pub success: bool,
    pub dynamic_swap_fee: U256,
}

/// Result of before swap hook
#[derive(Debug, Clone)]
pub struct BeforeSwapResult {
    pub success: bool,
    pub hook_adjusted_balances_scaled_18: Vec<U256>,
}

/// Result of after swap hook
#[derive(Debug, Clone)]
pub struct AfterSwapResult {
    pub success: bool,
    pub hook_adjusted_amount_calculated_raw: U256,
}

/// Result of before add liquidity hook
#[derive(Debug, Clone)]
pub struct BeforeAddLiquidityResult {
    pub success: bool,
    pub hook_adjusted_balances_scaled_18: Vec<U256>,
}

/// Result of after add liquidity hook
#[derive(Debug, Clone)]
pub struct AfterAddLiquidityResult {
    pub success: bool,
    pub hook_adjusted_amounts_in_raw: Vec<U256>,
}

/// Result of before remove liquidity hook
#[derive(Debug, Clone)]
pub struct BeforeRemoveLiquidityResult {
    pub success: bool,
    pub hook_adjusted_balances_scaled_18: Vec<U256>,
}

/// Result of after remove liquidity hook
#[derive(Debug, Clone)]
pub struct AfterRemoveLiquidityResult {
    pub success: bool,
    pub hook_adjusted_amounts_out_raw: Vec<U256>,
}
