"""
Balancer Maths Python

Python implementation of mathematics for Balancer pools.
"""

__version__ = "0.1.0"

from .common.types import (
    AddLiquidityInput,
    AddLiquidityKind,
    RemoveLiquidityInput,
    RemoveLiquidityKind,
    SwapInput,
    SwapKind,
)

# Pool types - these are the actual class names from the codebase
from .pools.buffer.buffer_data import BufferState
from .pools.gyro.gyro_eclp import GyroECLP
from .pools.stable.stable import Stable
from .pools.weighted.weighted import Weighted

# Main public API
from .vault.vault import Vault

__all__ = [
    # Core classes
    "Vault",
    "SwapInput",
    "SwapKind",
    "AddLiquidityInput",
    "AddLiquidityKind",
    "RemoveLiquidityInput",
    "RemoveLiquidityKind",
    # Pool types
    "Weighted",
    "Stable",
    "GyroECLP",
    "BufferState",
]
