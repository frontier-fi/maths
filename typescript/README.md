# Frontier Finance Maths

Typescript implementation of maths for Balancer V3 pools, forked from [balancer-maths](https://github.com/balancer/balancer-maths).

## Installation

Published on npm as [`@frontier-fi/maths`](https://www.npmjs.com/package/@frontier-fi/maths):

```bash
pnpm add @frontier-fi/maths
```

To swap it in for the upstream package without changing any imports, install it under the upstream name with an npm alias:

```json
"@balancer-labs/balancer-maths": "npm:@frontier-fi/maths@^0.1.0"
```

## Releasing

Releases are automated with [changesets](https://github.com/changesets/changesets) and the `Typescript Release` workflow:

1. In a PR that changes the package, run `pnpm changeset` (from `typescript/`), pick the bump type and describe the change. Commit the generated file in `.changeset/`.
2. When the PR is merged to `main`, the workflow opens (or updates) a `chore: version packages` PR that bumps `package.json` and writes `CHANGELOG.md`.
3. Merging that PR publishes the new version to npm (trusted publishing with provenance), then tags `vX.Y.Z` and creates a GitHub release.

The workflow runs in the `release` GitHub Actions environment (deployments limited to `main`). The version PR is opened by the `maxyz-actions` GitHub App (client ID hardcoded in the workflow, private key from the `MAXYZ_ACTIONS_PRIVATE_KEY` org secret). Because the PR comes from an app rather than `GITHUB_TOKEN`, the PR checks run on it.

Local development uses pnpm 12 (pinned in `packageManager`).

## Hooks Support

No built-in hooks are bundled in this package, but generic hook plumbing is supported so custom hooks can be plugged in via `customHookClasses`:

- Implement the `HookBase` interface and pass a map of hook constructors to `new Vault({ customHookClasses })`.
- When a pool state specifies `hookType`, pass the matching `HookState` (extending `HookStateBase`) as the optional third argument to `vault.swap`, `vault.addLiquidity`, or `vault.removeLiquidity`.

## Examples

### Swap

```typescript
const vault = new Vault();

const pool = {
  chainId: '11155111',
  blockNumber: '5955146',
  poolType: 'WEIGHTED',
  poolAddress: '0x204d4194e4e42364e3d1841d0a9b1ef857879c31',
  tokens: [
    '0x7b79995e5f793A07Bc00c21412e50Ecae098E7f9',
    '0xb19382073c7A0aDdbb56Ac6AF1808Fa49e377B75'
  ],
  scalingFactors: [ 1000000000000000000n, 1000000000000000000n ],
  weights: [ 500000000000000000n, 500000000000000000n ],
  swapFee: 1000000000000000n,
  balances: [ 64604926441576011n, 46686842105263157924n ],
  tokenRates: [ 1000000000000000000n, 1000000000000000000n ],
  totalSupply: 1736721048412749353n
};

const calculatedAmount = vault.swap(
    {
        amountRaw,
        tokenIn,
        tokenOut,
        swapKind,
    },
    pool,
);
```

### Add Liquidity

```typescript
const vault = new Vault();

const pool = {
  chainId: '11155111',
  blockNumber: '5955145',
  poolType: 'WEIGHTED',
  poolAddress: '0x204d4194e4e42364e3d1841d0a9b1ef857879c31',
  tokens: [
    '0x7b79995e5f793A07Bc00c21412e50Ecae098E7f9',
    '0xb19382073c7A0aDdbb56Ac6AF1808Fa49e377B75'
  ],
  scalingFactors: [ 1000000000000000000n, 1000000000000000000n ],
  weights: [ 500000000000000000n, 500000000000000000n ],
  swapFee: 0n,
  balances: [ 64604926441576011n, 46686842105263157924n ],
  tokenRates: [ 1000000000000000000n, 1000000000000000000n ],
  totalSupply: 1736721048412749353n
}

const calculatedAmounts = vault.addLiquidity(
    {
        pool: pool.poolAddress,
        maxAmountsIn: inputAmountsRaw,
        minBptAmountOut: bptOutRaw,
        kind,
    },
    pool,
);
```

### Remove Liquidity

```typescript
const vault = new Vault();

const poolState = {
    poolType: 'WEIGHTED',
    chainId: '11155111',
    blockNumber: '5955145',
    poolAddress: '0x03722034317d8fb16845213bd3ce15439f9ce136',
    tokens: [
        '0x7b79995e5f793A07Bc00c21412e50Ecae098E7f9',
        '0xb19382073c7A0aDdbb56Ac6AF1808Fa49e377B75',
    ],
    scalingFactors: [1000000000000000000n, 1000000000000000000n],
    weights: [500000000000000000n, 500000000000000000n],
    swapFee: 100000000000000000n,
    aggregateSwapFee: 0n,
    balancesLiveScaled18: [5000000000000000n, 5000000000000000000n],
    tokenRates: [1000000000000000000n, 1000000000000000000n],
    totalSupply: 158113883008415798n,
    supportsUnbalancedLiquidity: true,
};

const removeLiquidityInput = {
    pool: '0x03722034317d8fb16845213bd3ce15439f9ce136',
    minAmountsOutRaw: [1n, 1n],
    maxBptAmountInRaw: 10000000000000n,
    kind: RemoveKind.PROPORTIONAL,
};

const outPutAmount = vault.removeLiquidity(removeLiquidityInput, poolState);
```

