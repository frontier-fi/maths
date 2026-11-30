import pytest

from src.pools.gyro.gyro_eclp_math import (
    DerivedEclpParams,
    EclpParams,
    GyroECLPMath,
    MaxBalancesExceededError,
    MaxInvariantExceededError,
    Vector2,
)


def calculate_circular_invariant(
    balances: list[int], numerator: int, denominator: int
) -> tuple[int, int]:
    one = 10**18
    one_xp = 10**38
    # The ratio is the tangent of half the angle of tauBeta from the y-axis.
    x = 2 * numerator * denominator
    y = denominator**2 - numerator**2
    length = denominator**2 + numerator**2
    tau_alpha = Vector2(3 * one_xp // 5, 4 * one_xp // 5)
    tau_beta = Vector2(x * one_xp // length, y * one_xp // length)
    params = EclpParams(alpha=3 * one // 4, beta=x * one // y, c=one, s=0, lambda_=one)
    derived = DerivedEclpParams(
        tauAlpha=tau_alpha,
        tauBeta=tau_beta,
        u=0,
        v=tau_alpha.y,
        w=0,
        z=tau_beta.x,
        dSq=one_xp,
    )
    return GyroECLPMath.calculate_invariant_with_error(balances, params, derived)


def test_balance_limit():
    balance = 5 * 10**33

    calculate_circular_invariant([balance, balance], 1, 2)
    with pytest.raises(MaxBalancesExceededError):
        calculate_circular_invariant([balance, balance + 1], 1, 2)


def test_invariant_limit():
    balance = 2 * 10**33
    excessive_balance = 21 * 10**32
    invariant, error = calculate_circular_invariant([balance, balance], 1000, 2999)

    assert 3 * 10**36 < invariant + error <= 3 * 10**37
    with pytest.raises(MaxInvariantExceededError):
        calculate_circular_invariant([excessive_balance, excessive_balance], 1000, 2999)
