# AMD Graphics Demo

A high-performance Rust graphics application optimized for AMD GPUs using Vulkan and WGPU.

## Features

- **AMD GPU Optimized**: Uses Vulkan backend for maximum performance on AMD hardware
- **Cross-platform**: Works on Windows, macOS, and Linux
- **Modern Rust**: Built with the latest Rust graphics ecosystem

## Technologies Used

- **WGPU**: High-level graphics API that provides Vulkan access
- **Winit**: Cross-platform window creation and event handling
- **Vulkan**: Low-level graphics API for AMD GPU optimization

## AMD-Specific Optimizations

1. **Vulkan Backend**: Prioritizes Vulkan which performs exceptionally well on AMD GPUs
2. **High Performance**: Configured with `PowerPreference::HighPerformance`
3. **Direct GPU Access**: Low-level control over graphics operations

## Running the Demo

```bash
cargo run
```

The demo displays a colorful triangle with vertex colors:
- Red vertex at top
- Green vertex at bottom-left
- Blue vertex at bottom-right

## System Requirements

- Rust 1.70+
- AMD graphics card with Vulkan support
- Updated graphics drivers

## Development

To extend this project:
1. Modify `src/main.rs` for additional graphics features
2. Update `src/shader.wgsl` for custom shaders
3. Add more complex geometry and textures

This serves as a foundation for AMD GPU-accelerated applications like games, simulations, and computational graphics.