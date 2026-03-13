use crate::capture::{CaptureBackend, Frame};
use windows::core::{ComInterface, Result};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_CPU_ACCESS_READ,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_SDK_VERSION,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::{
    Common::DXGI_FORMAT_B8G8R8A8_UNORM, Common::DXGI_SAMPLE_DESC, CreateDXGIFactory1,
    IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;

pub struct DxgiBackend {
    hwnd: HWND,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    dupl: IDXGIOutputDuplication,
    staging_texture: Option<ID3D11Texture2D>,
}

impl DxgiBackend {
    pub fn new(hwnd: HWND) -> Result<Self> {
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }?;
        let adapter: IDXGIAdapter1 = unsafe { factory.EnumAdapters1(0) }?;

        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        let mut feature_level = D3D_FEATURE_LEVEL_11_0;

        unsafe {
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut feature_level),
                Some(&mut context),
            )?;
        }

        let device = device.unwrap();
        let context = context.unwrap();

        let output = unsafe { adapter.EnumOutputs(0)? };
        let output1: IDXGIOutput1 = output.cast()?;
        let dupl = unsafe { output1.DuplicateOutput(&device)? };

        Ok(Self {
            hwnd,
            device,
            context,
            dupl,
            staging_texture: None,
        })
    }

    fn ensure_staging_texture(&mut self, width: u32, height: u32) -> Result<()> {
        if let Some(ref tex) = self.staging_texture {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            unsafe { tex.GetDesc(&mut desc) };
            if desc.Width == width && desc.Height == height {
                return Ok(());
            }
        }

        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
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

impl CaptureBackend for DxgiBackend {
    fn capture_frame(&mut self) -> std::result::Result<Frame, Box<dyn std::error::Error>> {
        let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource: Option<IDXGIResource> = None;

        unsafe {
            match self
                .dupl
                .AcquireNextFrame(100, &mut frame_info, &mut resource)
            {
                Ok(_) => {
                    let res = resource.unwrap();
                    let tex: ID3D11Texture2D = res.cast()?;
                    let mut desc = D3D11_TEXTURE2D_DESC::default();
                    tex.GetDesc(&mut desc);

                    self.ensure_staging_texture(desc.Width, desc.Height)?;
                    let staging = self.staging_texture.as_ref().unwrap();

                    self.context.CopyResource(staging, &tex);
                    let _ = self.dupl.ReleaseFrame();

                    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                    self.context
                        .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;

                    let mut rect = RECT::default();
                    let _ = GetWindowRect(self.hwnd, &mut rect);

                    let win_width = (rect.right - rect.left).max(0) as u32;
                    let win_height = (rect.bottom - rect.top).max(0) as u32;

                    let mut data = vec![0u8; (win_width * win_height * 4) as usize];
                    let src_ptr = mapped.pData as *const u8;
                    let row_pitch = mapped.RowPitch as usize;

                    let start_x = rect.left.max(0) as usize;
                    let start_y = rect.top.max(0) as usize;

                    for y in 0..win_height as usize {
                        let src_row = src_ptr.add((start_y + y) * row_pitch + start_x * 4);
                        let dest_row =
                            &mut data[y * win_width as usize * 4..(y + 1) * win_width as usize * 4];

                        for x in 0..win_width as usize {
                            let b = *src_row.add(x * 4);
                            let g = *src_row.add(x * 4 + 1);
                            let r = *src_row.add(x * 4 + 2);
                            let a = *src_row.add(x * 4 + 3);

                            dest_row[x * 4] = r;
                            dest_row[x * 4 + 1] = g;
                            dest_row[x * 4 + 2] = b;
                            dest_row[x * 4 + 3] = a;
                        }
                    }

                    self.context.Unmap(staging, 0);

                    Ok(Frame {
                        width: win_width,
                        height: win_height,
                        data,
                    })
                }
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => Err("Timeout".into()),
                Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST => Err("Access Lost".into()),
                Err(e) => Err(e.into()),
            }
        }
    }
}
