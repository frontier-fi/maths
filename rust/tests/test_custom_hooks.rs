use alloy_primitives::U256;
use balancer_maths_rust::common::errors::PoolError;
use balancer_maths_rust::common::types::{
    AddLiquidityInput, AddLiquidityKind, BasePoolState, PoolState, PoolStateOrBuffer,
    RemoveLiquidityInput, RemoveLiquidityKind, SwapInput, SwapKind, SwapParams,
};
use balancer_maths_rust::hooks::types::{
    AfterAddLiquidityResult, AfterRemoveLiquidityResult, AfterSwapParams, AfterSwapResult,
    BeforeAddLiquidityResult, BeforeRemoveLiquidityResult, BeforeSwapResult, DynamicSwapFeeResult,
};
use balancer_maths_rust::vault::add_liquidity::add_liquidity;
use balancer_maths_rust::vault::remove_liquidity::remove_liquidity;
use balancer_maths_rust::vault::swap::swap;
use balancer_maths_rust::{HookBase, HookConfig, HookState, Vault, WeightedPool, WeightedState};

const WAD: u64 = 1_000_000_000_000_000_000;

fn sample_weighted_pool(hook_type: Option<&str>) -> PoolState {
    let one = U256::from(WAD);
    let half = U256::from(WAD / 2);
    let base = BasePoolState {
        pool_address: "0x03722034317d8fb16845213bd3ce15439f9ce136".to_string(),
        pool_type: "WEIGHTED".to_string(),
        tokens: vec![
            "0x7b79995e5f793A07Bc00c21412e50Ecae098E7f9".to_string(),
            "0xb19382073c7A0aDdbb56Ac6AF1808Fa49e377B75".to_string(),
        ],
        scaling_factors: vec![U256::ONE, U256::ONE],
        token_rates: vec![one, one],
        balances_live_scaled_18: vec![one * U256::from(2), one * U256::from(2)],
        swap_fee: U256::from(WAD / 100), // 1%
        aggregate_swap_fee: U256::ZERO,
        total_supply: one,
        supports_unbalanced_liquidity: true,
        hook_type: hook_type.map(ToString::to_string),
    };
    PoolState::Weighted(WeightedState::new(base, vec![half, half]))
}

fn sample_swap_input(pool_state: &PoolState) -> SwapInput {
    let base = pool_state.base();
    SwapInput {
        amount_raw: U256::from(100_000_000u64),
        swap_kind: SwapKind::GivenIn,
        token_in: base.tokens[0].clone(),
        token_out: base.tokens[1].clone(),
    }
}

fn sample_add_input(pool_state: &PoolState) -> AddLiquidityInput {
    AddLiquidityInput {
        pool: pool_state.base().pool_address.clone(),
        max_amounts_in_raw: vec![U256::from(1_000_000u64), U256::from(1_000_000u64)],
        min_bpt_amount_out_raw: U256::ZERO,
        kind: AddLiquidityKind::Unbalanced,
    }
}

fn sample_remove_input(pool_state: &PoolState) -> RemoveLiquidityInput {
    RemoveLiquidityInput {
        pool: pool_state.base().pool_address.clone(),
        min_amounts_out_raw: vec![U256::ONE, U256::ONE],
        max_bpt_amount_in_raw: U256::from(100_000_000u64),
        kind: RemoveLiquidityKind::Proportional,
    }
}

fn weighted_pool_instance(pool_state: &PoolState) -> WeightedPool {
    match pool_state {
        PoolState::Weighted(ws) => WeightedPool::from(ws.clone()),
        _ => unreachable!(),
    }
}

struct FlagHook {
    name: &'static str,
    config: HookConfig,
}

impl HookBase for FlagHook {
    fn hook_type(&self) -> &str {
        self.name
    }

    fn config(&self) -> &HookConfig {
        &self.config
    }
}

struct DummyHookState;

impl HookState for DummyHookState {
    fn hook_type(&self) -> &str {
        "Dummy"
    }
}

#[derive(Clone)]
struct SwapHookState {
    adjusted_balances: Vec<U256>,
    dynamic_swap_fee: U256,
    adjusted_out_raw: U256,
    fail_before: bool,
    fail_after: bool,
}

impl HookState for SwapHookState {
    fn hook_type(&self) -> &str {
        "CustomSwap"
    }
}

struct CustomSwapHook {
    config: HookConfig,
}

impl CustomSwapHook {
    fn new(enable_hook_adjusted_amounts: bool) -> Self {
        Self {
            config: HookConfig {
                should_call_before_swap: true,
                should_call_compute_dynamic_swap_fee: true,
                should_call_after_swap: true,
                enable_hook_adjusted_amounts,
                ..HookConfig::default()
            },
        }
    }
}

impl HookBase for CustomSwapHook {
    fn hook_type(&self) -> &str {
        "CustomSwap"
    }

    fn config(&self) -> &HookConfig {
        &self.config
    }

    fn on_before_swap(
        &self,
        _swap_params: &SwapParams,
        hook_state: &dyn HookState,
    ) -> BeforeSwapResult {
        match hook_state.downcast_ref::<SwapHookState>() {
            Some(state) => BeforeSwapResult {
                success: !state.fail_before,
                hook_adjusted_balances_scaled_18: state.adjusted_balances.clone(),
            },
            None => BeforeSwapResult {
                success: false,
                hook_adjusted_balances_scaled_18: vec![],
            },
        }
    }

    fn on_compute_dynamic_swap_fee(
        &self,
        _swap_params: &SwapParams,
        static_swap_fee_percentage: &U256,
        hook_state: &dyn HookState,
    ) -> DynamicSwapFeeResult {
        match hook_state.downcast_ref::<SwapHookState>() {
            Some(state) => DynamicSwapFeeResult {
                success: true,
                dynamic_swap_fee: state.dynamic_swap_fee,
            },
            None => DynamicSwapFeeResult {
                success: false,
                dynamic_swap_fee: *static_swap_fee_percentage,
            },
        }
    }

    fn on_after_swap(
        &self,
        _after_swap_params: &AfterSwapParams,
        hook_state: &dyn HookState,
    ) -> AfterSwapResult {
        match hook_state.downcast_ref::<SwapHookState>() {
            Some(state) => AfterSwapResult {
                success: !state.fail_after,
                hook_adjusted_amount_calculated_raw: state.adjusted_out_raw,
            },
            None => AfterSwapResult {
                success: false,
                hook_adjusted_amount_calculated_raw: U256::ZERO,
            },
        }
    }
}

struct AddHookState {
    adjusted_balances: Vec<U256>,
    adjusted_amounts_in_raw: Vec<U256>,
    fail_before: bool,
    fail_after: bool,
}

impl HookState for AddHookState {
    fn hook_type(&self) -> &str {
        "CustomAdd"
    }
}

struct CustomAddHook {
    config: HookConfig,
}

impl CustomAddHook {
    fn new(enable_hook_adjusted_amounts: bool) -> Self {
        Self {
            config: HookConfig {
                should_call_before_add_liquidity: true,
                should_call_after_add_liquidity: true,
                enable_hook_adjusted_amounts,
                ..HookConfig::default()
            },
        }
    }
}

impl HookBase for CustomAddHook {
    fn hook_type(&self) -> &str {
        "CustomAdd"
    }

    fn config(&self) -> &HookConfig {
        &self.config
    }

    fn on_before_add_liquidity(
        &self,
        _kind: AddLiquidityKind,
        _max_amounts_in_scaled_18: &[U256],
        _min_bpt_amount_out: &U256,
        _balances_scaled_18: &[U256],
        hook_state: &dyn HookState,
    ) -> BeforeAddLiquidityResult {
        match hook_state.downcast_ref::<AddHookState>() {
            Some(state) => BeforeAddLiquidityResult {
                success: !state.fail_before,
                hook_adjusted_balances_scaled_18: state.adjusted_balances.clone(),
            },
            None => BeforeAddLiquidityResult {
                success: false,
                hook_adjusted_balances_scaled_18: vec![],
            },
        }
    }

    fn on_after_add_liquidity(
        &self,
        _kind: AddLiquidityKind,
        _amounts_in_scaled_18: &[U256],
        _amounts_in_raw: &[U256],
        _bpt_amount_out: &U256,
        _balances_scaled_18: &[U256],
        hook_state: &dyn HookState,
    ) -> AfterAddLiquidityResult {
        match hook_state.downcast_ref::<AddHookState>() {
            Some(state) => AfterAddLiquidityResult {
                success: !state.fail_after,
                hook_adjusted_amounts_in_raw: state.adjusted_amounts_in_raw.clone(),
            },
            None => AfterAddLiquidityResult {
                success: false,
                hook_adjusted_amounts_in_raw: vec![],
            },
        }
    }
}

struct ExitFeeHookState {
    exit_fee_percentage: U256,
    fail_before: bool,
    fail_after: bool,
}

impl HookState for ExitFeeHookState {
    fn hook_type(&self) -> &str {
        "CustomExitFee"
    }
}

struct CustomExitFeeHook {
    config: HookConfig,
}

impl CustomExitFeeHook {
    fn new(enable_hook_adjusted_amounts: bool) -> Self {
        Self {
            config: HookConfig {
                should_call_before_remove_liquidity: true,
                should_call_after_remove_liquidity: true,
                enable_hook_adjusted_amounts,
                ..HookConfig::default()
            },
        }
    }
}

impl HookBase for CustomExitFeeHook {
    fn hook_type(&self) -> &str {
        "CustomExitFee"
    }

    fn config(&self) -> &HookConfig {
        &self.config
    }

    fn on_before_remove_liquidity(
        &self,
        _kind: RemoveLiquidityKind,
        _max_bpt_amount_in: &U256,
        _min_amounts_out_scaled_18: &[U256],
        balances_scaled_18: &[U256],
        hook_state: &dyn HookState,
    ) -> BeforeRemoveLiquidityResult {
        match hook_state.downcast_ref::<ExitFeeHookState>() {
            Some(state) => BeforeRemoveLiquidityResult {
                success: !state.fail_before,
                hook_adjusted_balances_scaled_18: balances_scaled_18.to_vec(),
            },
            None => BeforeRemoveLiquidityResult {
                success: false,
                hook_adjusted_balances_scaled_18: vec![],
            },
        }
    }

    fn on_after_remove_liquidity(
        &self,
        _kind: RemoveLiquidityKind,
        _bpt_amount_in: &U256,
        _amounts_out_scaled_18: &[U256],
        amounts_out_raw: &[U256],
        _balances_scaled_18: &[U256],
        hook_state: &dyn HookState,
    ) -> AfterRemoveLiquidityResult {
        match hook_state.downcast_ref::<ExitFeeHookState>() {
            Some(state) => {
                let wad = U256::from(WAD);
                let adjusted = amounts_out_raw
                    .iter()
                    .map(|amount| {
                        let fee = (*amount * state.exit_fee_percentage) / wad;
                        *amount - fee
                    })
                    .collect();
                AfterRemoveLiquidityResult {
                    success: !state.fail_after,
                    hook_adjusted_amounts_out_raw: adjusted,
                }
            }
            None => AfterRemoveLiquidityResult {
                success: false,
                hook_adjusted_amounts_out_raw: vec![],
            },
        }
    }
}

#[test]
fn vault_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Vault>();
}

#[test]
fn none_and_empty_hook_type_use_default_hook() {
    let vault = Vault::new();
    let pool_none = sample_weighted_pool(None);
    let pool_empty = sample_weighted_pool(Some(""));

    let swap_in = sample_swap_input(&pool_none);
    let add_in = sample_add_input(&pool_none);
    let remove_in = sample_remove_input(&pool_none);

    assert_eq!(
        vault
            .swap(
                &swap_in,
                &PoolStateOrBuffer::Pool(Box::new(pool_none.clone())),
                None,
            )
            .unwrap(),
        vault
            .swap(
                &swap_in,
                &PoolStateOrBuffer::Pool(Box::new(pool_empty.clone())),
                None,
            )
            .unwrap()
    );
    assert_eq!(
        vault.add_liquidity(&add_in, &pool_none, None).unwrap(),
        vault.add_liquidity(&add_in, &pool_empty, None).unwrap()
    );
    assert_eq!(
        vault
            .remove_liquidity(&remove_in, &pool_none, None)
            .unwrap(),
        vault
            .remove_liquidity(&remove_in, &pool_empty, None)
            .unwrap()
    );
}

#[test]
fn unknown_hook_returns_unsupported_hook_type() {
    let vault_empty = Vault::new();
    let vault_with_other = Vault::with_hooks([(
        "OtherHook".to_string(),
        Box::new(FlagHook {
            name: "OtherHook",
            config: HookConfig::default(),
        }) as Box<dyn HookBase>,
    )]);
    let pool_state = sample_weighted_pool(Some("UnknownHook"));
    let expected = PoolError::UnsupportedHookType("UnknownHook".to_string());

    for vault in [&vault_empty, &vault_with_other] {
        assert_eq!(
            vault
                .swap(
                    &sample_swap_input(&pool_state),
                    &PoolStateOrBuffer::Pool(Box::new(pool_state.clone())),
                    None,
                )
                .unwrap_err(),
            expected
        );
        assert_eq!(
            vault
                .add_liquidity(&sample_add_input(&pool_state), &pool_state, None)
                .unwrap_err(),
            expected
        );
        assert_eq!(
            vault
                .remove_liquidity(&sample_remove_input(&pool_state), &pool_state, None)
                .unwrap_err(),
            expected
        );
    }
}

#[test]
fn registered_hook_without_state_returns_no_state_for_hook() {
    let vault = Vault::with_hooks([(
        "Dummy".to_string(),
        Box::new(FlagHook {
            name: "Dummy",
            config: HookConfig::default(),
        }) as Box<dyn HookBase>,
    )]);
    let pool_state = sample_weighted_pool(Some("Dummy"));
    let expected = PoolError::NoStateForHook("Dummy".to_string());

    assert_eq!(
        vault
            .swap(
                &sample_swap_input(&pool_state),
                &PoolStateOrBuffer::Pool(Box::new(pool_state.clone())),
                None,
            )
            .unwrap_err(),
        expected
    );
    assert_eq!(
        vault
            .add_liquidity(&sample_add_input(&pool_state), &pool_state, None)
            .unwrap_err(),
        expected
    );
    assert_eq!(
        vault
            .remove_liquidity(&sample_remove_input(&pool_state), &pool_state, None)
            .unwrap_err(),
        expected
    );
}

#[test]
fn low_level_vault_fns_return_no_state_for_hook_instead_of_panicking() {
    let pool_state = sample_weighted_pool(Some("Flag"));
    let pool = weighted_pool_instance(&pool_state);
    let expected = PoolError::NoStateForHook("Flag".to_string());

    let swap_flags = [
        HookConfig {
            should_call_before_swap: true,
            ..HookConfig::default()
        },
        HookConfig {
            should_call_compute_dynamic_swap_fee: true,
            ..HookConfig::default()
        },
        HookConfig {
            should_call_after_swap: true,
            ..HookConfig::default()
        },
    ];
    for config in swap_flags {
        let hook = FlagHook {
            name: "Flag",
            config,
        };
        assert_eq!(
            swap(
                &sample_swap_input(&pool_state),
                &pool_state,
                &pool,
                &hook,
                None
            )
            .unwrap_err(),
            expected
        );
    }

    let add_flags = [
        HookConfig {
            should_call_before_add_liquidity: true,
            ..HookConfig::default()
        },
        HookConfig {
            should_call_after_add_liquidity: true,
            ..HookConfig::default()
        },
    ];
    for config in add_flags {
        let hook = FlagHook {
            name: "Flag",
            config,
        };
        assert_eq!(
            add_liquidity(
                &sample_add_input(&pool_state),
                &pool_state,
                &pool,
                &hook,
                None
            )
            .unwrap_err(),
            expected
        );
    }

    let remove_flags = [
        HookConfig {
            should_call_before_remove_liquidity: true,
            ..HookConfig::default()
        },
        HookConfig {
            should_call_after_remove_liquidity: true,
            ..HookConfig::default()
        },
    ];
    for config in remove_flags {
        let hook = FlagHook {
            name: "Flag",
            config,
        };
        assert_eq!(
            remove_liquidity(
                &sample_remove_input(&pool_state),
                &pool_state,
                &pool,
                &hook,
                None
            )
            .unwrap_err(),
            expected
        );
    }
}

#[test]
fn custom_swap_hook_callbacks_and_mismatched_state() {
    let base_pool = sample_weighted_pool(None);
    let hooked_pool = sample_weighted_pool(Some("CustomSwap"));
    let pool_or_buf = PoolStateOrBuffer::Pool(Box::new(hooked_pool.clone()));
    let swap_in = sample_swap_input(&hooked_pool);

    let baseline = Vault::new()
        .swap(
            &swap_in,
            &PoolStateOrBuffer::Pool(Box::new(base_pool)),
            None,
        )
        .unwrap();

    // Adjusted amounts disabled: dynamic fee (5%) + doubled balances take effect, adjusted_out_raw ignored.
    let vault_unadjusted = Vault::with_hooks([(
        "CustomSwap".to_string(),
        Box::new(CustomSwapHook::new(false)) as Box<dyn HookBase>,
    )]);
    let one = U256::from(WAD);
    let state = SwapHookState {
        adjusted_balances: vec![one * U256::from(2), one * U256::from(4)],
        dynamic_swap_fee: U256::from(WAD / 20), // 5%
        adjusted_out_raw: U256::from(12345u64),
        fail_before: false,
        fail_after: false,
    };
    let out_unadjusted = vault_unadjusted
        .swap(&swap_in, &pool_or_buf, Some(&state))
        .unwrap();
    assert_ne!(out_unadjusted, baseline);
    assert_ne!(out_unadjusted, state.adjusted_out_raw);

    // Adjusted amounts enabled: on_after_swap overrides output.
    let vault_adjusted = Vault::with_hooks([(
        "CustomSwap".to_string(),
        Box::new(CustomSwapHook::new(true)) as Box<dyn HookBase>,
    )]);
    assert_eq!(
        vault_adjusted
            .swap(&swap_in, &pool_or_buf, Some(&state))
            .unwrap(),
        U256::from(12345u64)
    );

    // Error propagation for before/after failures.
    let fail_before = SwapHookState {
        fail_before: true,
        ..state.clone()
    };
    assert_eq!(
        vault_adjusted
            .swap(&swap_in, &pool_or_buf, Some(&fail_before))
            .unwrap_err(),
        PoolError::BeforeSwapHookFailed
    );
    let fail_after = SwapHookState {
        fail_after: true,
        ..state
    };
    assert_eq!(
        vault_adjusted
            .swap(&swap_in, &pool_or_buf, Some(&fail_after))
            .unwrap_err(),
        PoolError::AfterSwapHookFailed
    );

    // Mismatched concrete HookState downcasts to None cleanly (no panic).
    assert_eq!(
        vault_adjusted
            .swap(&swap_in, &pool_or_buf, Some(&DummyHookState))
            .unwrap_err(),
        PoolError::BeforeSwapHookFailed
    );
}

#[test]
fn custom_add_liquidity_hook_callbacks_and_mismatched_state() {
    let base_pool = sample_weighted_pool(None);
    let hooked_pool = sample_weighted_pool(Some("CustomAdd"));
    let add_in = sample_add_input(&hooked_pool);
    let baseline = Vault::new()
        .add_liquidity(&add_in, &base_pool, None)
        .unwrap();

    let one = U256::from(WAD);
    let state = AddHookState {
        adjusted_balances: vec![one * U256::from(2), one * U256::from(2)],
        adjusted_amounts_in_raw: vec![U256::from(111u64), U256::from(222u64)],
        fail_before: false,
        fail_after: false,
    };

    let vault_unadjusted = Vault::with_hooks([(
        "CustomAdd".to_string(),
        Box::new(CustomAddHook::new(false)) as Box<dyn HookBase>,
    )]);
    assert_eq!(
        vault_unadjusted
            .add_liquidity(&add_in, &hooked_pool, Some(&state))
            .unwrap(),
        baseline
    );

    let vault_adjusted = Vault::with_hooks([(
        "CustomAdd".to_string(),
        Box::new(CustomAddHook::new(true)) as Box<dyn HookBase>,
    )]);
    let res = vault_adjusted
        .add_liquidity(&add_in, &hooked_pool, Some(&state))
        .unwrap();
    assert_eq!(res.amounts_in_raw, state.adjusted_amounts_in_raw);

    let fail_before = AddHookState {
        adjusted_balances: state.adjusted_balances.clone(),
        adjusted_amounts_in_raw: state.adjusted_amounts_in_raw.clone(),
        fail_before: true,
        fail_after: false,
    };
    assert_eq!(
        vault_adjusted
            .add_liquidity(&add_in, &hooked_pool, Some(&fail_before))
            .unwrap_err(),
        PoolError::BeforeAddLiquidityHookFailed
    );

    let fail_after = AddHookState {
        adjusted_balances: state.adjusted_balances,
        adjusted_amounts_in_raw: state.adjusted_amounts_in_raw,
        fail_before: false,
        fail_after: true,
    };
    assert_eq!(
        vault_adjusted
            .add_liquidity(&add_in, &hooked_pool, Some(&fail_after))
            .unwrap_err(),
        PoolError::AfterAddLiquidityHookFailed
    );

    assert_eq!(
        vault_adjusted
            .add_liquidity(&add_in, &hooked_pool, Some(&DummyHookState))
            .unwrap_err(),
        PoolError::BeforeAddLiquidityHookFailed
    );
}

#[test]
fn custom_remove_liquidity_exit_fee_hook_and_mismatched_state() {
    let base_pool = sample_weighted_pool(None);
    let hooked_pool = sample_weighted_pool(Some("CustomExitFee"));
    let remove_in = sample_remove_input(&hooked_pool);
    let baseline = Vault::new()
        .remove_liquidity(&remove_in, &base_pool, None)
        .unwrap();

    let state = ExitFeeHookState {
        exit_fee_percentage: U256::from(50_000_000_000_000_000u64), // 5%
        fail_before: false,
        fail_after: false,
    };

    let vault_unadjusted = Vault::with_hooks([(
        "CustomExitFee".to_string(),
        Box::new(CustomExitFeeHook::new(false)) as Box<dyn HookBase>,
    )]);
    assert_eq!(
        vault_unadjusted
            .remove_liquidity(&remove_in, &hooked_pool, Some(&state))
            .unwrap(),
        baseline
    );

    let vault_adjusted = Vault::with_hooks([(
        "CustomExitFee".to_string(),
        Box::new(CustomExitFeeHook::new(true)) as Box<dyn HookBase>,
    )]);
    let res = vault_adjusted
        .remove_liquidity(&remove_in, &hooked_pool, Some(&state))
        .unwrap();
    let wad = U256::from(WAD);
    let expected_out: Vec<U256> = baseline
        .amounts_out_raw
        .iter()
        .map(|amount| *amount - (*amount * state.exit_fee_percentage) / wad)
        .collect();
    assert_eq!(res.bpt_amount_in_raw, baseline.bpt_amount_in_raw);
    assert_eq!(res.amounts_out_raw, expected_out);
    assert!(res.amounts_out_raw[0] < baseline.amounts_out_raw[0]);

    let fail_before = ExitFeeHookState {
        exit_fee_percentage: state.exit_fee_percentage,
        fail_before: true,
        fail_after: false,
    };
    assert_eq!(
        vault_adjusted
            .remove_liquidity(&remove_in, &hooked_pool, Some(&fail_before))
            .unwrap_err(),
        PoolError::BeforeRemoveLiquidityHookFailed
    );

    let fail_after = ExitFeeHookState {
        exit_fee_percentage: state.exit_fee_percentage,
        fail_before: false,
        fail_after: true,
    };
    assert_eq!(
        vault_adjusted
            .remove_liquidity(&remove_in, &hooked_pool, Some(&fail_after))
            .unwrap_err(),
        PoolError::AfterRemoveLiquidityHookFailed
    );

    assert_eq!(
        vault_adjusted
            .remove_liquidity(&remove_in, &hooked_pool, Some(&DummyHookState))
            .unwrap_err(),
        PoolError::BeforeRemoveLiquidityHookFailed
    );
}

#[test]
fn unimplemented_enabled_callbacks_fail_closed() {
    let pool_state = sample_weighted_pool(Some("Flag"));
    let pool_or_buf = PoolStateOrBuffer::Pool(Box::new(pool_state.clone()));

    let swap_cases = [
        (
            HookConfig {
                should_call_after_swap: true,
                enable_hook_adjusted_amounts: true,
                ..HookConfig::default()
            },
            PoolError::AfterSwapHookFailed,
        ),
        (
            HookConfig {
                should_call_before_swap: true,
                ..HookConfig::default()
            },
            PoolError::BeforeSwapHookFailed,
        ),
    ];
    for (config, expected) in swap_cases {
        let vault = Vault::with_hooks([(
            "Flag".to_string(),
            Box::new(FlagHook {
                name: "Flag",
                config,
            }) as Box<dyn HookBase>,
        )]);
        assert_eq!(
            vault
                .swap(
                    &sample_swap_input(&pool_state),
                    &pool_or_buf,
                    Some(&DummyHookState),
                )
                .unwrap_err(),
            expected
        );
    }

    let add_cases = [
        (
            HookConfig {
                should_call_before_add_liquidity: true,
                ..HookConfig::default()
            },
            PoolError::BeforeAddLiquidityHookFailed,
        ),
        (
            HookConfig {
                should_call_after_add_liquidity: true,
                ..HookConfig::default()
            },
            PoolError::AfterAddLiquidityHookFailed,
        ),
    ];
    for (config, expected) in add_cases {
        let vault = Vault::with_hooks([(
            "Flag".to_string(),
            Box::new(FlagHook {
                name: "Flag",
                config,
            }) as Box<dyn HookBase>,
        )]);
        assert_eq!(
            vault
                .add_liquidity(
                    &sample_add_input(&pool_state),
                    &pool_state,
                    Some(&DummyHookState),
                )
                .unwrap_err(),
            expected
        );
    }

    let remove_cases = [
        (
            HookConfig {
                should_call_before_remove_liquidity: true,
                ..HookConfig::default()
            },
            PoolError::BeforeRemoveLiquidityHookFailed,
        ),
        (
            HookConfig {
                should_call_after_remove_liquidity: true,
                ..HookConfig::default()
            },
            PoolError::AfterRemoveLiquidityHookFailed,
        ),
    ];
    for (config, expected) in remove_cases {
        let vault = Vault::with_hooks([(
            "Flag".to_string(),
            Box::new(FlagHook {
                name: "Flag",
                config,
            }) as Box<dyn HookBase>,
        )]);
        assert_eq!(
            vault
                .remove_liquidity(
                    &sample_remove_input(&pool_state),
                    &pool_state,
                    Some(&DummyHookState),
                )
                .unwrap_err(),
            expected
        );
    }
}

struct DynamicFeeHookState {
    dynamic_swap_fee: U256,
    success: bool,
}

impl HookState for DynamicFeeHookState {
    fn hook_type(&self) -> &str {
        "DynamicFee"
    }
}

struct DynamicFeeHook {
    config: HookConfig,
}

impl DynamicFeeHook {
    fn new() -> Self {
        Self {
            config: HookConfig {
                should_call_compute_dynamic_swap_fee: true,
                ..HookConfig::default()
            },
        }
    }
}

impl HookBase for DynamicFeeHook {
    fn hook_type(&self) -> &str {
        "DynamicFee"
    }

    fn config(&self) -> &HookConfig {
        &self.config
    }

    fn on_compute_dynamic_swap_fee(
        &self,
        _swap_params: &SwapParams,
        static_swap_fee_percentage: &U256,
        hook_state: &dyn HookState,
    ) -> DynamicSwapFeeResult {
        match hook_state.downcast_ref::<DynamicFeeHookState>() {
            Some(state) => DynamicSwapFeeResult {
                success: state.success,
                dynamic_swap_fee: state.dynamic_swap_fee,
            },
            None => DynamicSwapFeeResult {
                success: false,
                dynamic_swap_fee: *static_swap_fee_percentage,
            },
        }
    }
}

#[test]
fn custom_dynamic_swap_fee_hook_matches_static_fee() {
    let dynamic_fee = U256::from(WAD / 20); // 5%
    let base_pool = sample_weighted_pool(None); // 1% static fee
    let hooked_pool = sample_weighted_pool(Some("DynamicFee"));
    let static_dynamic_fee_pool = match sample_weighted_pool(None) {
        PoolState::Weighted(mut ws) => {
            ws.base.swap_fee = dynamic_fee;
            PoolState::Weighted(ws)
        }
        _ => unreachable!(),
    };

    let vault = Vault::with_hooks([(
        "DynamicFee".to_string(),
        Box::new(DynamicFeeHook::new()) as Box<dyn HookBase>,
    )]);
    let base_tokens = base_pool.base().tokens.clone();

    let state_ok = DynamicFeeHookState {
        dynamic_swap_fee: dynamic_fee,
        success: true,
    };
    let state_fail = DynamicFeeHookState {
        dynamic_swap_fee: dynamic_fee,
        success: false,
    };

    for swap_kind in [SwapKind::GivenIn, SwapKind::GivenOut] {
        let swap_in = SwapInput {
            amount_raw: U256::from(100_000_000u64),
            swap_kind,
            token_in: base_tokens[0].clone(),
            token_out: base_tokens[1].clone(),
        };

        let hooked_result = vault
            .swap(
                &swap_in,
                &PoolStateOrBuffer::Pool(Box::new(hooked_pool.clone())),
                Some(&state_ok),
            )
            .unwrap();
        let expected = vault
            .swap(
                &swap_in,
                &PoolStateOrBuffer::Pool(Box::new(static_dynamic_fee_pool.clone())),
                None,
            )
            .unwrap();
        let static_baseline = vault
            .swap(
                &swap_in,
                &PoolStateOrBuffer::Pool(Box::new(base_pool.clone())),
                None,
            )
            .unwrap();

        assert_eq!(hooked_result, expected);
        assert_ne!(hooked_result, static_baseline);

        let fallback_result = vault
            .swap(
                &swap_in,
                &PoolStateOrBuffer::Pool(Box::new(hooked_pool.clone())),
                Some(&state_fail),
            )
            .unwrap();
        assert_eq!(fallback_result, static_baseline);
    }
}
