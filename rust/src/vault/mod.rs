//! Vault operations for Balancer pools

pub mod add_liquidity;
pub mod base_pool_math;
pub mod remove_liquidity;
pub mod swap;

use crate::common::errors::PoolError;
use crate::common::pool_base::PoolBase;
use crate::common::types::*;
use crate::hooks::types::HookState;
use crate::hooks::{DefaultHook, HookBase};
use crate::pools::buffer::erc4626_buffer_wrap_or_unwrap;
use crate::vault::add_liquidity::add_liquidity;
use crate::vault::remove_liquidity::remove_liquidity;
use crate::vault::swap::swap;
use alloy_primitives::U256;
use std::collections::HashMap;

/// Main vault interface for pool operations
pub struct Vault {
    default_hook: DefaultHook,
    hooks: HashMap<String, Box<dyn HookBase>>,
}

impl Vault {
    /// Create a new vault instance with no custom hooks registered
    pub fn new() -> Self {
        Self {
            default_hook: DefaultHook::new(),
            hooks: HashMap::new(),
        }
    }

    /// Create a new vault instance with custom hooks registered by hook type name
    pub fn with_hooks(hooks: impl IntoIterator<Item = (String, Box<dyn HookBase>)>) -> Self {
        Self {
            default_hook: DefaultHook::new(),
            hooks: hooks.into_iter().collect(),
        }
    }

    /// Get hook instance based on hook type
    fn get_hook(
        &self,
        hook_type: Option<&str>,
        hook_state: Option<&dyn HookState>,
    ) -> Result<&dyn HookBase, PoolError> {
        match hook_type {
            Some(ht) if !ht.is_empty() => {
                let hook = self
                    .hooks
                    .get(ht)
                    .ok_or_else(|| PoolError::UnsupportedHookType(ht.to_string()))?;
                if hook_state.is_none() {
                    return Err(PoolError::NoStateForHook(ht.to_string()));
                }
                Ok(hook.as_ref())
            }
            _ => Ok(&self.default_hook),
        }
    }

    /// Perform a swap operation
    pub fn swap(
        &self,
        swap_input: &SwapInput,
        pool_state_or_buffer: &PoolStateOrBuffer,
        hook_state: Option<&dyn HookState>,
    ) -> Result<U256, PoolError> {
        match pool_state_or_buffer {
            PoolStateOrBuffer::Pool(pool_state) => {
                let base_state = pool_state.base();

                // Create pool instance
                let pool: Box<dyn PoolBase> = match pool_state.as_ref() {
                    PoolState::Weighted(weighted_state) => {
                        // Use the weights from the WeightedState directly
                        Box::new(crate::pools::weighted::WeightedPool::from(
                            weighted_state.clone(),
                        ))
                    }
                    PoolState::Stable(stable_state) => Box::new(
                        crate::pools::stable::StablePool::new(stable_state.mutable.clone()),
                    ),
                    PoolState::GyroECLP(gyro_eclp_state) => Box::new(
                        crate::pools::gyro::GyroECLPPool::new(gyro_eclp_state.immutable.clone()),
                    ),
                    _ => return Err(PoolError::UnsupportedPoolType(base_state.pool_type.clone())),
                };

                // Get hook instance
                let hook = self.get_hook(base_state.hook_type.as_deref(), hook_state)?;

                // Execute swap
                swap(swap_input, pool_state, pool.as_ref(), hook, hook_state)
            }
            PoolStateOrBuffer::Buffer(buffer_state) => Ok(erc4626_buffer_wrap_or_unwrap(
                swap_input,
                buffer_state.as_ref(),
            )?),
        }
    }

    /// Add liquidity to a pool
    pub fn add_liquidity(
        &self,
        add_liquidity_input: &AddLiquidityInput,
        pool_state: &PoolState,
        hook_state: Option<&dyn HookState>,
    ) -> Result<AddLiquidityResult, PoolError> {
        let base_state = pool_state.base();

        // Create pool instance
        let pool: Box<dyn PoolBase> = match pool_state {
            PoolState::Weighted(weighted_state) => {
                // Use the weights from the WeightedState directly
                Box::new(crate::pools::weighted::WeightedPool::from(
                    weighted_state.clone(),
                ))
            }
            PoolState::Stable(stable_state) => Box::new(crate::pools::stable::StablePool::new(
                stable_state.mutable.clone(),
            )),
            PoolState::GyroECLP(gyro_eclp_state) => Box::new(
                crate::pools::gyro::GyroECLPPool::new(gyro_eclp_state.immutable.clone()),
            ),
            _ => return Err(PoolError::UnsupportedPoolType(base_state.pool_type.clone())),
        };

        // Create hook instance
        let hook = self.get_hook(base_state.hook_type.as_deref(), hook_state)?;

        add_liquidity(
            add_liquidity_input,
            pool_state,
            pool.as_ref(),
            hook,
            hook_state,
        )
    }

    /// Remove liquidity from a pool
    pub fn remove_liquidity(
        &self,
        remove_liquidity_input: &RemoveLiquidityInput,
        pool_state: &PoolState,
        hook_state: Option<&dyn HookState>,
    ) -> Result<RemoveLiquidityResult, PoolError> {
        let base_state = pool_state.base();

        // Create pool instance
        let pool: Box<dyn PoolBase> = match pool_state {
            PoolState::Weighted(weighted_state) => {
                // Use the weights from the WeightedState directly
                Box::new(crate::pools::weighted::WeightedPool::from(
                    weighted_state.clone(),
                ))
            }
            PoolState::Stable(stable_state) => Box::new(crate::pools::stable::StablePool::new(
                stable_state.mutable.clone(),
            )),
            PoolState::GyroECLP(gyro_eclp_state) => Box::new(
                crate::pools::gyro::GyroECLPPool::new(gyro_eclp_state.immutable.clone()),
            ),
            _ => return Err(PoolError::UnsupportedPoolType(base_state.pool_type.clone())),
        };

        // Create hook instance
        let hook = self.get_hook(base_state.hook_type.as_deref(), hook_state)?;

        remove_liquidity(
            remove_liquidity_input,
            pool_state,
            pool.as_ref(),
            hook,
            hook_state,
        )
    }
}

impl Default for Vault {
    fn default() -> Self {
        Vault::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pools::weighted::WeightedState;

    fn sample_hooked_weighted_pool() -> PoolState {
        let one = U256::from(1_000_000_000_000_000_000u64);
        let half = U256::from(500_000_000_000_000_000u64);
        let base = BasePoolState {
            pool_address: "0x03722034317d8fb16845213bd3ce15439f9ce136".to_string(),
            pool_type: "WEIGHTED".to_string(),
            tokens: vec![
                "0x7b79995e5f793A07Bc00c21412e50Ecae098E7f9".to_string(),
                "0xb19382073c7A0aDdbb56Ac6AF1808Fa49e377B75".to_string(),
            ],
            scaling_factors: vec![one, one],
            token_rates: vec![one, one],
            balances_live_scaled_18: vec![one * U256::from(2), one * U256::from(2)],
            swap_fee: U256::from(10_000_000_000_000_000u64),
            aggregate_swap_fee: U256::ZERO,
            total_supply: one,
            supports_unbalanced_liquidity: true,
            hook_type: Some("ExitFee".to_string()),
        };
        PoolState::Weighted(WeightedState::new(base, vec![half, half]))
    }

    #[test]
    fn rejects_unsupported_hook_type() {
        let vault = Vault::new();
        let pool_state = sample_hooked_weighted_pool();
        let base = pool_state.base();
        let expected = PoolError::UnsupportedHookType("ExitFee".to_string());

        let swap_res = vault.swap(
            &SwapInput {
                amount_raw: U256::from(1_000_000u64),
                swap_kind: SwapKind::GivenIn,
                token_in: base.tokens[0].clone(),
                token_out: base.tokens[1].clone(),
            },
            &PoolStateOrBuffer::Pool(Box::new(pool_state.clone())),
            None,
        );
        assert_eq!(swap_res.unwrap_err(), expected);

        let add_res = vault.add_liquidity(
            &AddLiquidityInput {
                pool: base.pool_address.clone(),
                max_amounts_in_raw: vec![U256::from(1_000_000u64), U256::from(1_000_000u64)],
                min_bpt_amount_out_raw: U256::ZERO,
                kind: AddLiquidityKind::Unbalanced,
            },
            &pool_state,
            None,
        );
        assert_eq!(add_res.unwrap_err(), expected);

        let remove_res = vault.remove_liquidity(
            &RemoveLiquidityInput {
                pool: base.pool_address.clone(),
                min_amounts_out_raw: vec![U256::ONE, U256::ONE],
                max_bpt_amount_in_raw: U256::from(1_000_000u64),
                kind: RemoveLiquidityKind::Proportional,
            },
            &pool_state,
            None,
        );
        assert_eq!(remove_res.unwrap_err(), expected);
    }
}
