## 2024-06-21 - Optimize grid rendering loop via safe slice iteration
**Learning:** In tight rendering loops over 1D arrays simulating 2D grids, replacing point-by-point `.get(idx)` bounds checking with whole-row `.get(start..end)` slice extraction + `.iter().chain()` reduces iteration overhead significantly (measured ~46% speedup).
**Action:** Prefer safe slice iterators over individual index lookups inside tight rendering and matrix traversal loops in Rust to let the compiler elide bounds checks.
## 2024-07-02 - Merge map generation iterations
**Learning:** Combining multiple independent iterations over the same vector (like in map generation) into a single pass reduces loop overhead and improves cache locality, leading to measurable performance gains (~9% speedup in this case).
**Action:** When performing multiple independent passes over the same data structure, consider combining them into a single loop to improve performance, provided it doesn't significantly harm readability or correctness.
