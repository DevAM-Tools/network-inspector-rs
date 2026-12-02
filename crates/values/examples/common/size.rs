// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Shared `const` buffer-sizing helper for text-formatting example programs.

/// Returns the larger of `a` and `b`, usable in a `const` (where `Ord::max` is not).
pub(crate) const fn max(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
