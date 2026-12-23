# Memory on the other side

A graphics card has its own memory. Your `Vec` is in the computer's main memory, where the card's
kernels can't use it, so data has to be copied over and the results copied back. GPUs built into the
processor share the main memory, but the API is the same for both, so the same program works on
either.

## Opening the GPU

```rust,ignore
let adapter = adapter::find()?;                    // which driver (written for you)
let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
    required_limits: adapter.limits(),
    ..Default::default()
}))?;
```

- The **device** creates things: buffers and kernels.
- The **queue** takes work and runs it in order.

`request_device` is async because in a browser it has to be. We have nothing else to do meanwhile,
so `pollster::block_on` simply waits. You wrote a `block_on` yourself in chapter 20.

`..Default::default()` means "every other field gets its default". C has the same idea: `(Desc){
.limits = l }` sets the rest to zero. In Rust the type decides what its defaults are.

## A buffer says what it's for

```rust,ignore
let buffer = device.create_buffer(&BufferDescriptor {
    label: None,
    size: 4 * n,                                   // in bytes
    usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
    mapped_at_creation: false,
});
queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&data));   // &[f32] seen as &[u8]
```

`usage` lets the driver pick the right kind of memory. Using a buffer for something you didn't list
is an error with a clear message.

In C you'd write `(uint8_t *)data`. C allows that cast for any type at all, including structs with
uninitialised padding. `bytemuck::cast_slice` allows it only for types where every byte is
meaningful, and the compiler checks that through a trait, `Pod` ("plain old data").

## Reading back takes two steps

The CPU can't look inside a kernel's buffer. You copy it to a second one, a *staging* buffer that
the CPU can see, and then *map* that into your program's memory.

```text
 kernel's buffer ──copy──▶ staging buffer ──map──▶ &[u8] in your program
  STORAGE | COPY_SRC        COPY_DST | MAP_READ
```

```rust,ignore
let mut encoder = device.create_command_encoder(&Default::default());
encoder.copy_buffer_to_buffer(&buffer, 0, &staging, 0, size);  // recorded, not done yet
queue.submit([encoder.finish()]);                              // now the GPU starts
staging.map_async(MapMode::Read, .., |r| r.unwrap());          // "tell me when it's ready"
gpu.synchronize();                                             // wait for all of that
let bytes = staging.get_mapped_range(..)?;
```

Everything here is *asynchronous*. The CPU records commands and submits them, and the GPU does them
later. That's what makes it fast: the CPU can prepare more work instead of waiting. It also means
that nothing is finished until you wait for it.

## Freeing it

There's no `free` call. When a `GpuTensor` is dropped, its buffer goes with it, by the same RAII you
saw in chapter 14. If the GPU is still using it, wgpu keeps it alive until the work is done. In C,
freeing a buffer that queued work still needs is a classic crash.

## Your task

`Gpu::new` in `wgpu/src/device.rs` (leave `dispatch` for the next milestone), and `from_host`,
`to_host` and `reshape` in `wgpu/src/tensor.rs`.

## Traps

- **Bytes or elements?** Buffer sizes are in bytes, tensor lengths in `f32`s.
- **Empty tensors.** A buffer used by a kernel can't be empty, so `zeros` always makes at least 4
  bytes. `to_host` must return only `self.len()` values.
- **Forgetting to wait.** `get_mapped_range` before `synchronize` returns an error: not mapped yet.

## See also

- [`wgpu::Buffer`: mapping](https://docs.rs/wgpu/latest/wgpu/struct.Buffer.html#mapping-buffers)
- [`bytemuck`](https://docs.rs/bytemuck)
