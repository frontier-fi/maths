//! Hook implementations for Balancer pools

pub mod types;

use crate::common::types::{AddLiquidityKind, RemoveLiquidityKind, SwapParams};
use crate::hooks::types::{
    AfterAddLiquidityResult, AfterRemoveLiquidityResult, AfterSwapParams, AfterSwapResult,
    BeforeAddLiquidityResult, BeforeRemoveLiquidityResult, BeforeSwapResult, DynamicSwapFeeResult,
    HookState,
};
use alloy_primitives::U256;

/// Hook configuration flags
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HookConfig {
    /// Whether to call compute dynamic swap fee
    pub should_call_compute_dynamic_swap_fee: bool,
    /// Whether to call before swap
    pub should_call_before_swap: bool,
    /// Whether to call after swap
    pub should_call_after_swap: bool,
    /// Whether to call before add liquidity
    pub should_call_before_add_liquidity: bool,
    /// Whether to call after add liquidity
    pub should_call_after_add_liquidity: bool,
    /// Whether to call before remove liquidity
    pub should_call_before_remove_liquidity: bool,
    /// Whether to call after remove liquidity
    pub should_call_after_remove_liquidity: bool,
    /// Whether to enable hook adjusted amounts
    pub enable_hook_adjusted_amounts: bool,
}

/// Trait for pool hooks (matches Python HookBase interface exactly)
pub trait HookBase: Send + Sync {
    /// Get the hook type
    fn hook_type(&self) -> &str;

    /// Get the hook configuration
    fn config(&self) -> &HookConfig;

    /// Process before add liquidity (matches Python on_before_add_liquidity)
    fn on_before_add_liquidity(
        &self,
        _kind: AddLiquidityKind,
        _max_amounts_in_scaled_18: &[U256],
        _min_bpt_amount_out: &U256,
        _balances_scaled_18: &[U256],
        _hook_state: &dyn HookState,
    ) -> BeforeAddLiquidityResult {
        BeforeAddLiquidityResult {
            success: false,
            hook_adjusted_balances_scaled_18: vec![],
        }
    }

    /// Process after add liquidity (matches Python on_after_add_liquidity)
    fn on_after_add_liquidity(
        &self,
        _kind: AddLiquidityKind,
        _amounts_in_scaled_18: &[U256],
        _amounts_in_raw: &[U256],
        _bpt_amount_out: &U256,
        _balances_scaled_18: &[U256],
        _hook_state: &dyn HookState,
    ) -> AfterAddLiquidityResult {
        AfterAddLiquidityResult {
            success: false,
            hook_adjusted_amounts_in_raw: vec![],
        }
    }

    /// Process before remove liquidity (matches Python on_before_remove_liquidity)
    fn on_before_remove_liquidity(
        &self,
        _kind: RemoveLiquidityKind,
        _max_bpt_amount_in: &U256,
        _min_amounts_out_scaled_18: &[U256],
        _balances_scaled_18: &[U256],
        _hook_state: &dyn HookState,
    ) -> BeforeRemoveLiquidityResult {
        BeforeRemoveLiquidityResult {
            success: false,
            hook_adjusted_balances_scaled_18: vec![],
        }
    }

    /// Process after remove liquidity (matches Python on_after_remove_liquidity)
    fn on_after_remove_liquidity(
        &self,
        _kind: RemoveLiquidityKind,
        _bpt_amount_in: &U256,
        _amounts_out_scaled_18: &[U256],
        _amounts_out_raw: &[U256],
        _balances_scaled_18: &[U256],
        _hook_state: &dyn HookState,
    ) -> AfterRemoveLiquidityResult {
        AfterRemoveLiquidityResult {
            success: false,
            hook_adjusted_amounts_out_raw: vec![],
        }
    }

    /// Process before swap (matches Python on_before_swap)
    fn on_before_swap(
        &self,
        _swap_params: &SwapParams,
        _hook_state: &dyn HookState,
    ) -> BeforeSwapResult {
        BeforeSwapResult {
            success: false,
            hook_adjusted_balances_scaled_18: vec![],
        }
    }

    /// Process after swap (matches Python on_after_swap)
    fn on_after_swap(
        &self,
        _after_swap_params: &AfterSwapParams,
        _hook_state: &dyn HookState,
    ) -> AfterSwapResult {
        AfterSwapResult {
            success: false,
            hook_adjusted_amount_calculated_raw: U256::ZERO,
        }
    }

    /// Compute dynamic swap fee (matches Python on_compute_dynamic_swap_fee)
    fn on_compute_dynamic_swap_fee(
        &self,
        _swap_params: &SwapParams,
        _static_swap_fee_percentage: &U256,
        _hook_state: &dyn HookState,
    ) -> DynamicSwapFeeResult {
        DynamicSwapFeeResult {
            success: false,
            dynamic_swap_fee: U256::ZERO,
        }
    }
}

/// Default hook implementation (matches Python DefaultHook)
pub struct DefaultHook {
    config: HookConfig,
}

impl DefaultHook {
    pub fn new() -> Self {
        Self {
            config: HookConfig::default(),
        }
    }
}

impl HookBase for DefaultHook {
    fn hook_type(&self) -> &str {
        "Default"
    }

    fn config(&self) -> &HookConfig {
        &self.config
    }
}

impl Default for DefaultHook {
    fn default() -> Self {
        DefaultHook::new()
    }
}
