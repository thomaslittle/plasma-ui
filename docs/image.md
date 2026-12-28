# Image

[Image](../plasma/image.blood) displays a texture uploaded by the application. Keep file and network access, decoding, retries and texture lifetime in the host. The [gallery sample](../examples/gallery/artwork.blood) generates RGBA8 pixels locally and uploads them before drawing.

```blood
let source = plasma.ImageSource { id: portrait,width: 160.0,height: 200.0 }
let photo = plasma.Image { source,width: 80.0,height: 80.0,fit: .Cover }
photo.render(mut v,"photo","Studio portrait",p)
```

## Layout and state

Use logical points for the source and frame. For two pixels per point, a 320 × 400 texture has an intrinsic size of 160 × 200. Leave both frame dimensions at zero to use the intrinsic size. Supply just one dimension to derive the other from the aspect ratio. Set both dimensions while loading when the aspect ratio is unknown. Place the image inside a container, since Blood assigns the entire viewport to a scene root.

- `.Contain` centers the largest undistorted image inside the frame. Unused space shows the parent surface.
- `.Cover` centers the smallest undistorted image that fills the frame and clips overflow on either axis.
- `.Stretch` fills both dimensions independently.

`frame()` returns the requested frame. A nonpositive, nonfinite or out-of-range result omits the view. `content()` returns the fitted size before clipping when ready and valid. A missing handle or invalid source uses the failure placeholder if a frame can be resolved.

`ImageState.Ready`, `.Loading` and `.Failed` share the same frame key and accessible image name. Pass localized loading and failure strings after the palette to replace “Loading” and “Unavailable”. A blank alternative makes the entire subtree decorative. Provide any Retry button separately. A nonzero handle must be live in the drawing window.

## Bounded cache

Create one `ImageCache.new()` per window. Use a stable integer key per asset revision. `get(key)` promotes a hit. `put(key,source)` inserts or replaces the most recently used entry and evicts the least recently used entry at capacity. The cache holds at most four handles. The caller sets the pixel and byte budgets before decoding and uploading.

- `.Some(handle)` transfers the new handle to the cache. Release the returned handle when safe. A none handle means nothing needs releasing.
- `.None` rejects invalid or external sources and a handle already owned by a different key. Ownership does not change. Never free another entry's handle after a duplicate rejection.
- Drain `pop()` and release each returned handle before closing the window. Do not evict textures referenced by a live frame. Never share cached IDs across windows.

See the [scene and eviction tests](../examples/gallery/media_tests.blood) and [private Linux checks](media.md).
