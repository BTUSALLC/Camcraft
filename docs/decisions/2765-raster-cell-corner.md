# 2765 - Raster cell corner arithmetic

## What was decided

`RasterGrid::cell_rect` keeps its `Option` return type. It computes each corner in `i128` and converts each result to `i64` with a checked conversion.

## Why

`RasterGrid::new` validates normal grids, but a large cell index can overflow the intermediate `i64` product before the final corner fits. Returning `None` preserves the existing API and refuses that impossible externally constructed case without wrapping or panicking.

## Considered and dropped

Changing `cell_rect` to return `Result` would name a new error but would require changes to its existing callers. A checked `i128` helper gives the required refusal while keeping the API stable.

## Cost to change later

Callers that need a diagnostic for an invalid externally constructed grid can replace `Option` with a dedicated error result in a separate API change.
