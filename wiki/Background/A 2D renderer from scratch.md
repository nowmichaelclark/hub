# A 2D renderer from scratch

---

**A 2D renderer from scratch** covers the main parts of a small sprite renderer written straight on OpenGL ES or WebGL, without a game engine: buffers that hold the sprites' vertex data, batching many sprites into one draw call, texture atlases, instanced drawing, and updating buffers every frame. Every call into the graphics interface costs processor time, so the aim of such a renderer is to draw many sprites with few calls and few changes of state.

WebGL 1 follows OpenGL ES 2.0 and WebGL 2 follows OpenGL ES 3.0, which adds instanced drawing to the core interface. The same advice applies to both: put the sprites in as few draw calls as possible, keep their images in shared textures, update buffers in place instead of creating new ones, and avoid calls that make the processor wait for the graphics processor.

**Contents**

- 1 WebGL and OpenGL ES
- 2 Buffers
  - 2.1 Usage hints
  - 2.2 Updating every frame
- 3 Batching
  - 3.1 Texture atlases
  - 3.2 Fewer state changes
- 4 Instancing
- 5 Calls that stall
- 6 Mobile GPUs
- 7 See also
- 8 References

## WebGL and OpenGL ES

WebGL gives web pages a graphics interface that closely follows OpenGL ES 2.0 and draws into an HTML canvas element. WebGL 2 is based on OpenGL ES 3.0, and it makes several former extensions part of the core interface, among them instanced drawing.[1]

## Buffers

### Usage hints

A buffer object holds data on the graphics processor, such as the positions and texture coordinates of vertices. In OpenGL ES 3, `glBufferData` creates a new data store for the bound buffer and deletes any store that was there before. Its usage argument is a hint about how the data will be used, not a limit on it. A static buffer is written once and read many times, a dynamic one is written again and again and read many times, and a stream buffer is written once and read only a few times at most.[2]

### Updating every frame

Emscripten's guide to WebGL performance advises updating buffers with `glBufferSubData` rather than calling `glBufferData` to resize a buffer while the program runs. For data that changes every frame, it suggests keeping two or three vertex buffers and using them in turn, so that the program never uploads into a buffer that is still in use, and it prefers dynamic buffers to stream ones. New resources should be created and uploaded a couple of frames before they are first drawn.[3]

## Batching

Mozilla's guide to WebGL best practices says that putting draw calls together into fewer, larger ones generally improves performance, and that 1,000 sprites should, if possible, be drawn with a single `drawArrays()` or `drawElements()` call. To draw separate objects in a single triangle strip, programs often add degenerate triangles, which have no area because two or more of their points are in the same place.[4] Arm's guide for its mobile graphics processors also warns against many small draw calls that are not batched together.[5]

### Texture atlases

A batch has to be split whenever the texture changes. Texture atlasing puts many images into one texture, often in a grid, so that more sprites fit into fewer, larger batches.[4] The Emscripten guide adds that atlases also make it possible to use instancing more often.[3]

### Fewer state changes

The Emscripten guide notes that every graphics call has some overhead, even a simple one. It advises changing only the state that the next draw call needs, keeping a copy of the current state in the renderer so that it never sets the same state twice, and avoiding designs that reset the graphics state to a fixed starting point after each operation. It also suggests sending many uniform values in one array call, or with uniform buffer objects in WebGL 2.[3] Mozilla's guide adds that drawing from vertex array objects that do not change is faster than changing the same vertex array object for every draw call, as the browser can keep the limits it has already checked.[4]

## Instancing

Instanced drawing draws the same set of vertices many times in one call. In OpenGL ES 3.0, `glDrawArraysInstanced` works like `glDrawArrays`, but it runs the range of vertices once for each instance, and the vertex shader can read the number of the current instance as `gl_InstanceID`. The function is not part of OpenGL ES 2.0.[6] `glVertexAttribDivisor` sets how often a vertex attribute moves to its next value: with a divisor of zero it moves once per vertex, and with a divisor of N it moves once every N instances.[7] A sprite renderer can therefore keep one shape in a buffer and give each instance its own values, such as a position or a part of the atlas, through an attribute with a divisor of one. The Emscripten guide recommends instanced rendering wherever it applies.[3]

## Calls that stall

Some WebGL calls, such as `getError` and `getParameter`, make the calling thread wait. Mozilla's guide says that even simple ones can take up to a millisecond, and longer if they must wait for all graphics work to finish, so production code should avoid them, above all on the browser's main thread, where they can make the whole page stutter. Reading pixels back to the processor with `readPixels()` also waits for the graphics work to finish, and the guide describes an asynchronous way to read data back instead.[4]

## Mobile GPUs

Mozilla's guide lists several points that matter most on phones. Compressed texture formats take less memory and are faster to sample, which saves the memory bandwidth that is scarce on mobile. Using high precision in every fragment shader stops content from working on some older mobile hardware. The RGB8 format is often slow because it is emulated, so RGBA8 is the better choice. A cheap way to trade quality for speed is to render into a smaller canvas and scale it up on the page.[4] The Emscripten guide advises using the lowest fragment shader precision that is good enough.[3]

## See also

- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Tilemaps and autotiling|Background/Tilemaps and autotiling]]
- [[Particles on a budget|Background/Particles on a budget]]
- [[Vector graphics on the GPU|Background/Vector graphics on the GPU]]

## References

1. ["WebGL: 2D and 3D graphics for the web"](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API). *MDN Web Docs*. Mozilla. Retrieved December 16, 2026.
2. ["glBufferData"](https://registry.khronos.org/OpenGL-Refpages/es3/html/glBufferData.xhtml). *OpenGL ES 3 reference pages*. Khronos Group. Retrieved December 16, 2026.
3. ["Optimizing WebGL"](https://emscripten.org/docs/optimizing/Optimizing-WebGL.html). *Emscripten documentation*. Retrieved December 16, 2026.
4. ["WebGL best practices"](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices). *MDN Web Docs*. Mozilla. Retrieved December 16, 2026.
5. *Arm GPU Best Practices Developer Guide* (PDF) (Revision 3.4, Issue 10). Arm. January 31, 2025. [Online](https://documentation-service.arm.com/static/67a62b17091bfc3e0a947695). Retrieved December 13, 2026.
6. ["glDrawArraysInstanced"](https://registry.khronos.org/OpenGL-Refpages/es3.0/html/glDrawArraysInstanced.xhtml). *OpenGL ES 3.0 reference pages*. Khronos Group. Retrieved December 16, 2026.
7. ["glVertexAttribDivisor"](https://registry.khronos.org/OpenGL-Refpages/es3/html/glVertexAttribDivisor.xhtml). *OpenGL ES 3 reference pages*. Khronos Group. Retrieved December 16, 2026.
