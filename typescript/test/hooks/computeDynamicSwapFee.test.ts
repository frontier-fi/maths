// pnpm test -- computeDynamicSwapFee.test.ts
import { describe, expect, test } from 'vitest';
import { SwapKind, SwapParams, Vault } from '../../src';
import { HookBase, HookState } from '@/hooks/types';

const STATIC_FEE = 100000000000000000n; // 10%
const DYNAMIC_FEE = 50000000000000000n; // 5%

const basePool = {
    poolType: 'WEIGHTED',
    chainId: '11155111',
    blockNumber: '5955145',
    poolAddress: '0xb2456a6f51530053bc41b0ee700fe6a2c37282e8',
    tokens: [
        '0x7b79995e5f793A07Bc00c21412e50Ecae098E7f9',
        '0xb19382073c7A0aDdbb56Ac6AF1808Fa49e377B75',
    ],
    scalingFactors: [1n, 1n],
    weights: [500000000000000000n, 500000000000000000n],
    swapFee: STATIC_FEE,
    aggregateSwapFee: 500000000000000000n,
    balancesLiveScaled18: [2000000000000000000n, 2000000000000000000n],
    tokenRates: [1000000000000000000n, 1000000000000000000n],
    totalSupply: 1000000000000000000n,
    supportsUnbalancedLiquidity: true,
};

const hookedPool = {
    ...basePool,
    hookType: 'DynamicFeeHook',
};

const staticDynamicFeePool = {
    ...basePool,
    swapFee: DYNAMIC_FEE,
};

describe('hook - computeDynamicSwapFee', () => {
    const vault = new Vault({
        customHookClasses: {
            DynamicFeeHook: DynamicFeeHook,
        },
    });

    test('should match static swap fee for GivenIn', () => {
        const swapInput = {
            swapKind: SwapKind.GivenIn,
            amountRaw: 100000000n,
            tokenIn: basePool.tokens[0],
            tokenOut: basePool.tokens[1],
        };
        const hookState = { dynamicSwapFee: DYNAMIC_FEE, success: true };

        const hookResult = vault.swap(swapInput, hookedPool, hookState);
        const expected = vault.swap(swapInput, staticDynamicFeePool);
        const staticBaseline = vault.swap(swapInput, basePool);

        expect(hookResult).to.eq(expected);
        expect(hookResult).to.not.eq(staticBaseline);
    });

    test('should match static swap fee for GivenOut', () => {
        const swapInput = {
            swapKind: SwapKind.GivenOut,
            amountRaw: 100000000n,
            tokenIn: basePool.tokens[0],
            tokenOut: basePool.tokens[1],
        };
        const hookState = { dynamicSwapFee: DYNAMIC_FEE, success: true };

        const hookResult = vault.swap(swapInput, hookedPool, hookState);
        const expected = vault.swap(swapInput, staticDynamicFeePool);
        const staticBaseline = vault.swap(swapInput, basePool);

        expect(hookResult).to.eq(expected);
        expect(hookResult).to.not.eq(staticBaseline);
    });

    test('should fall back to static swap fee when hook returns success false', () => {
        const hookState = { dynamicSwapFee: DYNAMIC_FEE, success: false };

        for (const swapKind of [SwapKind.GivenIn, SwapKind.GivenOut]) {
            const swapInput = {
                swapKind,
                amountRaw: 100000000n,
                tokenIn: basePool.tokens[0],
                tokenOut: basePool.tokens[1],
            };
            const hookResult = vault.swap(swapInput, hookedPool, hookState);
            const staticBaseline = vault.swap(swapInput, basePool);

            expect(hookResult).to.eq(staticBaseline);
        }
    });
});

class DynamicFeeHook implements HookBase {
    public shouldCallComputeDynamicSwapFee = true;
    public shouldCallBeforeSwap = false;
    public shouldCallAfterSwap = false;
    public shouldCallBeforeAddLiquidity = false;
    public shouldCallAfterAddLiquidity = false;
    public shouldCallBeforeRemoveLiquidity = false;
    public shouldCallAfterRemoveLiquidity = false;
    public enableHookAdjustedAmounts = false;

    onBeforeAddLiquidity() {
        return { success: false, hookAdjustedBalancesScaled18: [] };
    }
    onAfterAddLiquidity() {
        return { success: false, hookAdjustedAmountsInRaw: [] };
    }
    onBeforeRemoveLiquidity() {
        return { success: false, hookAdjustedBalancesScaled18: [] };
    }
    onAfterRemoveLiquidity() {
        return { success: false, hookAdjustedAmountsOutRaw: [] };
    }
    onBeforeSwap() {
        return { success: false, hookAdjustedBalancesScaled18: [] };
    }
    onAfterSwap() {
        return { success: false, hookAdjustedAmountCalculatedRaw: 0n };
    }
    onComputeDynamicSwapFee(
        _params: SwapParams,
        _pool: string,
        _staticSwapFeePercentage: bigint,
        hookState: HookState | unknown,
    ) {
        if (
            !(
                typeof hookState === 'object' &&
                hookState !== null &&
                'dynamicSwapFee' in hookState &&
                'success' in hookState
            )
        ) {
            throw new Error('Unexpected hookState');
        }
        return {
            success: hookState.success as boolean,
            dynamicSwapFee: hookState.dynamicSwapFee as bigint,
        };
    }
}
