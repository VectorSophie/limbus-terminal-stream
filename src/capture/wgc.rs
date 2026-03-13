use crate::capture::{CaptureBackend, Frame};
use windows::core::{ComInterface, Result};
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_CPU_ACCESS_READ,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1,
};
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;

pub struct WgcBackend {
    hwnd: HWND,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    frame_pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    staging_texture: Option<ID3D11Texture2D>,
    frame_buffer: Vec<u8>,
}

impl WgcBackend {
    pub fn new(hwnd: HWND) -> Result<Self> {
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }?;
        let adapter: IDXGIAdapter1 = unsafe { factory.EnumAdapters1(0) }?;

        let mut d3d_device = None;
        let mut d3d_context = None;

        unsafe {
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut d3d_device),
                None,
                Some(&mut d3d_context),
            )?;
        }

        let d3d_device = d3d_device.unwrap();
        let d3d_context = d3d_context.unwrap();

        let dxgi_device: IDXGIDevice = d3d_device.cast()?;
        let inspectable = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi_device)? };
        let winrt_device: IDirect3DDevice = inspectable.cast()?;

        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(hwnd)? };
        let item_size = item.Size()?;

        let frame_pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &winrt_device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            item_size,
        )?;

        let session = frame_pool.CreateCaptureSession(&item)?;
        session.StartCapture()?;

        Ok(Self {
            hwnd,
            device: d3d_device,
            context: d3d_context,
            frame_pool,
            session,
            staging_texture: None,
            frame_buffer: Vec::new(),
        })
    }

    fn ensure_buffers(&mut self, width: u32, height: u32) -> Result<()> {
        let size = (width * height * 4) as usize;
        if self.frame_buffer.len() != size {
            self.frame_buffer = vec![0u8; size];
        }

        if let Some(ref tex) = self.staging_texture {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            unsafe {
                tex.GetDesc(&mut desc);
            }
            if desc.Width >= width && desc.Height >= height {
                return Ok(());
            }
        }

        let desc = D3D11_TEXTURE2D_DESC {
            Width: width.max(1),
            Height: height.max(1),
            MipLevels: 1,
            ArraySize: 1,
            Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            MiscFlags: Default::default(),
        };

        let mut tex = None;
        unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut tex))? };
        self.staging_texture = tex;
        Ok(())
    }
}

impl CaptureBackend for WgcBackend {
    fn capture_frame(&mut self) -> std::result::Result<Frame, Box<dyn std::error::Error>> {
        let frame = self.frame_pool.TryGetNextFrame()?;
        let surface = frame.Surface()?;
        let access: IDirect3DDxgiInterfaceAccess = surface.cast()?;
        let texture: ID3D11Texture2D = unsafe { access.GetInterface()? };

        let mut tex_desc = D3D11_TEXTURE2D_DESC::default();
        unsafe {
            texture.GetDesc(&mut tex_desc);
        }

        let width = tex_desc.Width;
        let height = tex_desc.Height;

        self.ensure_buffers(width, height)?;
        let staging = self.staging_texture.as_ref().unwrap();

        unsafe {
            self.context.CopyResource(staging, &texture);

            let mut mapped = Default::default();
            self.context
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;

            let src_ptr = mapped.pData as *const u8;
            let row_pitch = mapped.RowPitch as usize;

            for y in 0..height as usize {
                let src_row = src_ptr.add(y * row_pitch);
                let dest_offset = y * width as usize * 4;

                for x in 0..width as usize {
                    let px = x * 4;
                    let b = *src_row.add(px);
                    let g = *src_row.add(px + 1);
                    let r = *src_row.add(px + 2);
                    let a = *src_row.add(px + 3);

                    let d = &mut self.frame_buffer[dest_offset + px..dest_offset + px + 4];
                    d[0] = r;
                    d[1] = g;
                    d[2] = b;
                    d[3] = a;
                }
            }

            self.context.Unmap(staging, 0);

            Ok(Frame {
                width,
                height,
                data: self.frame_buffer[0..(width * height * 4) as usize].to_vec(),
            })
        }
    }
}

impl Drop for WgcBackend {
    fn drop(&mut self) {}
}
