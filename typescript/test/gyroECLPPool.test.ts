// pnpm test -- gyroECLPPool.test.ts
import { describe, expect, test } from 'vitest';
import { GyroECLP, GyroECLPMath } from '../src/gyro';

function calculateCircularInvariant(
    balances: bigint[],
    numerator: bigint,
    denominator: bigint,
) {
    const one = 10n ** 18n;
    const oneXp = 10n ** 38n;
    // The ratio is the tangent of half the angle of tauBeta from the y-axis.
    const x = 2n * numerator * denominator;
    const y = denominator ** 2n - numerator ** 2n;
    const length = denominator ** 2n + numerator ** 2n;
    const tauAlpha = { x: (3n * oneXp) / 5n, y: (4n * oneXp) / 5n };
    const tauBeta = { x: (x * oneXp) / length, y: (y * oneXp) / length };

    return GyroECLPMath.calculateInvariantWithError(
        balances,
        {
            alpha: (3n * one) / 4n,
            beta: (x * one) / y,
            c: one,
            s: 0n,
            lambda: one,
        },
        {
            tauAlpha,
            tauBeta,
            u: 0n,
            v: tauAlpha.y,
            w: 0n,
            z: tauBeta.x,
            dSq: oneXp,
        },
    );
}

describe('gyro ECLP pool', () => {
    // params from testData/testData/11155111-7748718-GyroECLP.json
    const pool = new GyroECLP({
        paramsAlpha: 998502246630054917n,
        paramsBeta: 1000200040008001600n,
        paramsC: 707106781186547524n,
        paramsS: 707106781186547524n,
        paramsLambda: 4000000000000000000000n,
        tauAlphaX: -94861212813096057289512505574275160547n,
        tauAlphaY: 31644119574235279926451292677567331630n,
        tauBetaX: 37142269533113549537591131345643981951n,
        tauBetaY: 92846388265400743995957747409218517601n,
        u: 66001741173104803338721745994955553010n,
        v: 62245253919818011890633399060291020887n,
        w: 30601134345582732000058913853921008022n,
        z: -28859471639991253843240999485797747790n,
        dSq: 99999999999999999886624093342106115200n,
    });

    describe('parameter validation', () => {
        const { eclpParams, derivedECLPParams } = pool.poolParams;
        const one = 10n ** 18n;
        const oneXp = 10n ** 38n;

        test.each([0n, one / 2n, one - 1n])('rejects lambda %s', (lambda) => {
            expect(() =>
                GyroECLPMath.validateParams({ ...eclpParams, lambda }),
            ).toThrow('lambda must be >= 1000000000000000000');
        });

        test('accepts lambda equal to one', () => {
            GyroECLPMath.validateParams({ ...eclpParams, lambda: one });
        });

        test('checks the tauBeta squared norm independently of tauAlpha', () => {
            GyroECLPMath.validateDerivedParams(eclpParams, derivedECLPParams);
            expect(() =>
                GyroECLPMath.validateDerivedParams(eclpParams, {
                    ...derivedECLPParams,
                    tauBeta: {
                        ...derivedECLPParams.tauBeta,
                        y: derivedECLPParams.tauBeta.y + 10n ** 24n,
                    },
                }),
            ).toThrow('DerivedTauBetaNotNormalized()');
        });

        const denominatorParams = {
            ...derivedECLPParams,
            u: 0n,
            v: oneXp,
            w: 0n,
            z: 0n,
            dSq: oneXp,
        };

        test.each([0n, oneXp])('rejects a nonpositive denominator for v=%s', (v) => {
            expect(() =>
                GyroECLPMath.validateDerivedParams(eclpParams, {
                    ...denominatorParams,
                    v,
                }),
            ).toThrow('Invariant denominator must be > 0');
        });

        test.each([{ z: 10n ** 35n }, { v: -(10n ** 58n) }])(
            'rejects an out-of-range reciprocal for %o',
            (derivedOverrides) => {
                expect(() =>
                    GyroECLPMath.validateDerivedParams(eclpParams, {
                        ...denominatorParams,
                        ...derivedOverrides,
                    }),
                ).toThrow('mulDenominator must be >= 1 and <=');
            },
        );
    });

    test('accepts total balances of 1e34 and rejects one wei more', () => {
        const balance = 5n * 10n ** 33n;

        calculateCircularInvariant([balance, balance], 1n, 2n);
        expect(() =>
            calculateCircularInvariant([balance, balance + 1n], 1n, 2n),
        ).toThrow('Max assets exceeded');
    });

    test('accepts invariants above the old cap and rejects invariants above 3e37', () => {
        const balance = 2n * 10n ** 33n;
        const excessiveBalance = 21n * 10n ** 32n;
        const invariantLimit = 3n * 10n ** 37n;
        const [invariant, error] = calculateCircularInvariant(
            [balance, balance],
            1000n,
            2999n,
        );

        expect(GyroECLPMath._MAX_INVARIANT).toBe(invariantLimit);
        expect(invariant + error).toBeGreaterThan(3n * 10n ** 36n);
        expect(invariant + error).toBeLessThanOrEqual(invariantLimit);
        expect(() =>
            calculateCircularInvariant(
                [excessiveBalance, excessiveBalance],
                1000n,
                2999n,
            ),
        ).toThrow('Max invariant exceeded');
    });

    describe('getMaxSingleTokenRemoveAmount', () => {
        test('exact in, BPT scaling factor is 1', () => {
            const maxRemoveAmount = pool.getMaxSingleTokenRemoveAmount({
                isExactIn: true,
                totalSupply: 100000000000000000000n,
                tokenOutBalance: 40000000000000000000n,
                tokenOutScalingFactor: 1n,
                tokenOutRate: 1000000000000000000n,
            });
            expect(maxRemoveAmount).to.eq(
                340282366920938463363374607431768211456n,
            );
        });
    });
});
