## 2024-06-21 - Optimize grid rendering loop via safe slice iteration
**Learning:** In tight rendering loops over 1D arrays simulating 2D grids, replacing point-by-point `.get(idx)` bounds checking with whole-row `.get(start..end)` slice extraction + `.iter().chain()` reduces iteration overhead significantly (measured ~46% speedup).
**Action:** Prefer safe slice iterators over individual index lookups inside tight rendering and matrix traversal loops in Rust to let the compiler elide bounds checks.

## 2024-07-10 - Extract Deeply Nested Match Arm into Function
**Learning:** Extracting deeply nested match arms in Rust event loops into separate functions greatly improves code readability without impacting performance.
**Action:** When working with large match expressions (like TUI input handling), actively look to extract complex arms into their own functions, passing required state via references.
