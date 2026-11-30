// pnpm test -- gyroECLPPool.test.ts
import { describe, expect, test } from 'vitest';
import { GyroECLP, GyroECLPMath } from '../src/gyro';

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

    test('enforces the Solidity balance and invariant limits', () => {
        const { eclpParams, derivedECLPParams } = pool.poolParams;
        const balanceLimit = 10n ** 34n;
        const invariantLimit = 3n * 10n ** 37n;
        const balance = balanceLimit / 2n;

        expect(GyroECLPMath._MAX_INVARIANT).toBe(invariantLimit);
        GyroECLPMath.calculateInvariantWithError(
            [balance, balance],
            eclpParams,
            derivedECLPParams,
        );
        expect(() =>
            GyroECLPMath.calculateInvariantWithError(
                [balance, balance + 1n],
                eclpParams,
                derivedECLPParams,
            ),
        ).toThrow('Max assets exceeded');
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
