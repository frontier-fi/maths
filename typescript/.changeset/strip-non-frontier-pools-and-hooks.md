---
"@frontier-fi/maths": minor
---

Strip non-Frontier pool types (`Gyro2CLP`, `ReClamm`, `ReClammV2`, `QuantAMM`, `LiquidityBootstrapping`, `FixedPriceLBP`) and built-in Balancer hooks (`Akron`, `DirectionalFee`, `ExitFee`, `StableSurge`) so the package only contains Frontier-deployed pool components (`Weighted`, `Stable`, `GyroECLP`, and `Buffer`). Generic hook support (`HookBase`, `HookState`, `HookStateBase`, `hookType`, `customHookClasses`, and `Vault` hook plumbing) is retained for future custom hooks.
