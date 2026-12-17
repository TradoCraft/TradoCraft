# model-viewer 4.1.0

The 3D viewer of product media (`<model-viewer>`, [ADR 0096](../../../../docs/adr/0096-product-media-and-3d-viewer.md)),
served from the web UI's own origin so that its Content-Security-Policy allows scripts from `'self'` only.

- Source: the npm package `@google/model-viewer` 4.1.0, file `dist/model-viewer.min.js`, unchanged.
- Package integrity (npm): `sha512-7WB/jS6wfBfRl/tWhsUUvDMKFE1KlKME97coDLlZQfvJD0nCwjhES1lJ+k7wnmf7T3zMvCfn9mIjM/mgZapuig==`
- File: `sha384-T4vc5AP9W2o3EVVQC6Is5mbKqFE2eysxg1XHwaZLquK0SjtY+4cLHoN3j1mK/MmB`, the `integrity`
  the web UI loads it with (`crates/web-ui/src/pages/product_media.rs`).
- Licence: Apache-2.0 (`LICENSE`); the bundle includes Lit (BSD-3-Clause) and three.js (MIT), whose
  notices are kept in the file.

To update: download the new package from `https://registry.npmjs.org/@google/model-viewer/-/model-viewer-<version>.tgz`,
check it against the `integrity` npm lists for that version, copy `dist/model-viewer.min.js` and `LICENSE`
here, and change the version, the hashes above and the `integrity` in `product_media.rs`.
