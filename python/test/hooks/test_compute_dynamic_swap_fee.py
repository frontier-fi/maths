from types import SimpleNamespace
from typing import Protocol, TypeGuard

from src.common.swap_params import SwapParams
from src.common.types import SwapInput, SwapKind
from src.hooks.default_hook import DefaultHook
from src.hooks.types import DynamicSwapFeeResult, HookState
from src.pools.weighted.weighted_data import map_weighted_state
from src.vault.vault import Vault

STATIC_FEE = 100000000000000000  # 10%
DYNAMIC_FEE = 50000000000000000  # 5%

BASE_POOL = {
    "poolType": "WEIGHTED",
    "chainId": "11155111",
    "blockNumber": "5955145",
    "poolAddress": "0xb2456a6f51530053bc41b0ee700fe6a2c37282e8",
    "tokens": [
        "0x7b79995e5f793A07Bc00c21412e50Ecae098E7f9",
        "0xb19382073c7A0aDdbb56Ac6AF1808Fa49e377B75",
    ],
    "scalingFactors": [1, 1],
    "weights": [500000000000000000, 500000000000000000],
    "swapFee": STATIC_FEE,
    "balancesLiveScaled18": [2000000000000000000, 2000000000000000000],
    "tokenRates": [1000000000000000000, 1000000000000000000],
    "totalSupply": 1000000000000000000,
    "aggregateSwapFee": 500000000000000000,
}


class HasDynamicFee(Protocol):
    dynamic_swap_fee: int
    success: bool


def has_dynamic_fee(obj: object) -> TypeGuard[HasDynamicFee]:
    return hasattr(obj, "dynamic_swap_fee") and hasattr(obj, "success")


class DynamicFeeHook(DefaultHook):
    def __init__(self):
        super().__init__()
        self.should_call_compute_dynamic_swap_fee = True

    def on_compute_dynamic_swap_fee(
        self,
        swap_params: SwapParams,
        static_swap_fee_percentage: int,
        hook_state: HookState | object | None,
    ) -> DynamicSwapFeeResult:
        if not has_dynamic_fee(hook_state):
            raise ValueError(
                "hook_state must have dynamic_swap_fee and success attributes"
            )
        return DynamicSwapFeeResult(
            success=hook_state.success,
            dynamic_swap_fee=hook_state.dynamic_swap_fee,
        )


vault = Vault(
    custom_hook_classes={"DynamicFeeHook": DynamicFeeHook},
)


def _swap_input(swap_kind: SwapKind) -> SwapInput:
    tokens = BASE_POOL["tokens"]
    assert isinstance(tokens, list)
    return SwapInput(
        amount_raw=100000000,
        swap_kind=swap_kind,
        token_in=tokens[0],
        token_out=tokens[1],
    )


def test_compute_dynamic_swap_fee_given_in():
    swap_input = _swap_input(SwapKind.GIVENIN)
    hooked_pool = map_weighted_state({**BASE_POOL, "hookType": "DynamicFeeHook"})
    static_dynamic_fee_pool = map_weighted_state({**BASE_POOL, "swapFee": DYNAMIC_FEE})
    static_baseline_pool = map_weighted_state(BASE_POOL)

    hook_result = vault.swap(
        swap_input=swap_input,
        pool_state=hooked_pool,
        hook_state=SimpleNamespace(dynamic_swap_fee=DYNAMIC_FEE, success=True),
    )
    expected = vault.swap(swap_input=swap_input, pool_state=static_dynamic_fee_pool)
    baseline = vault.swap(swap_input=swap_input, pool_state=static_baseline_pool)

    assert hook_result == expected
    assert hook_result != baseline


def test_compute_dynamic_swap_fee_given_out():
    swap_input = _swap_input(SwapKind.GIVENOUT)
    hooked_pool = map_weighted_state({**BASE_POOL, "hookType": "DynamicFeeHook"})
    static_dynamic_fee_pool = map_weighted_state({**BASE_POOL, "swapFee": DYNAMIC_FEE})
    static_baseline_pool = map_weighted_state(BASE_POOL)

    hook_result = vault.swap(
        swap_input=swap_input,
        pool_state=hooked_pool,
        hook_state=SimpleNamespace(dynamic_swap_fee=DYNAMIC_FEE, success=True),
    )
    expected = vault.swap(swap_input=swap_input, pool_state=static_dynamic_fee_pool)
    baseline = vault.swap(swap_input=swap_input, pool_state=static_baseline_pool)

    assert hook_result == expected
    assert hook_result != baseline


def test_compute_dynamic_swap_fee_failure_falls_back_to_static_fee():
    hooked_pool = map_weighted_state({**BASE_POOL, "hookType": "DynamicFeeHook"})
    static_baseline_pool = map_weighted_state(BASE_POOL)
    hook_state = SimpleNamespace(dynamic_swap_fee=DYNAMIC_FEE, success=False)

    for swap_kind in (SwapKind.GIVENIN, SwapKind.GIVENOUT):
        swap_input = _swap_input(swap_kind)
        hook_result = vault.swap(
            swap_input=swap_input,
            pool_state=hooked_pool,
            hook_state=hook_state,
        )
        baseline = vault.swap(swap_input=swap_input, pool_state=static_baseline_pool)
        assert hook_result == baseline
