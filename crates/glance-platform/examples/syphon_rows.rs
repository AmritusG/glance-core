//! A Syphon server with a picture whose top is unmistakable, for proving row order in a client (macOS):
//! `cargo run --release -p glance-platform --example syphon_rows -- [--name N] [--seconds S] [--format rgba|bgra]`.
//! The texture is top-down as wgpu draws it (row 0 on top), 1920 x 1080: rows 0..32 red, the last 32 rows green,
//! between them red = x mod 256, green = y mod 256, blue 128 (a resample or a shift shows in every pixel).
//! A client that shows it upright has red at the top. Syphon.framework from the app bundle or
//! `GLANCE_SYPHON_FRAMEWORK`. Proof: `uehr-probe grab --name <N> --client gl --check none --out <dir>`.

#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    let mut name = "glance-core rows".to_string();
    let mut seconds = 20.0_f64;
    let mut format = wgpu::TextureFormat::Rgba8Unorm;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--name" => name = value()?,
            "--seconds" => seconds = value()?.parse().map_err(|e| format!("--seconds: {e}"))?,
            "--format" => {
                format = match value()?.as_str() {
                    "rgba" => wgpu::TextureFormat::Rgba8Unorm,
                    "bgra" => wgpu::TextureFormat::Bgra8Unorm,
                    f => return Err(format!("--format {f}: rgba or bgra")),
                }
            }
            _ => return Err(format!("unknown argument {a}")),
        }
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).map_err(|e| e.to_string())?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).map_err(|e| e.to_string())?;
    let (w, h) = (1920_u32, 1080_u32);
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("syphon_rows"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let bgra = format == wgpu::TextureFormat::Bgra8Unorm;
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let [r, g, b] = if y < 32 {
                [255, 0, 0]
            } else if y >= h - 32 {
                [0, 255, 0]
            } else {
                [(x % 256) as u8, (y % 256) as u8, 128]
            };
            px.extend_from_slice(&if bgra { [b, g, r, 255] } else { [r, g, b, 255] });
        }
    }
    queue.write_texture(
        tex.as_image_copy(),
        &px,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit([]);
    let server = glance_platform::SyphonServer::new(&name, &device, &queue)?;
    println!("serving \"{name}\" ({format:?}, {w}x{h}, red on top) for {seconds} s");
    let end = std::time::Instant::now() + std::time::Duration::from_secs_f64(seconds);
    while std::time::Instant::now() < end {
        queue.submit([]);
        server.publish(&tex)?;
        // Syphon's directory hears a server through a distributed notification delivered on the run loop (an app's
        // event loop runs it); a plain sleep would leave the server unseen.
        // SAFETY: kCFRunLoopDefaultMode is CoreFoundation's constant, valid for the process.
        let mode = unsafe { objc2_core_foundation::kCFRunLoopDefaultMode };
        let _ = objc2_core_foundation::CFRunLoop::run_in_mode(mode, 0.001, false);
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {}
