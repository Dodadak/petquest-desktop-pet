use crate::lang::t;
use crate::convert::{self, Image, Target};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use windows::core::{w, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE};
use windows::Win32::Graphics::Gdi::{
    CreateDCW, CreateFontW, DeleteDC, DeleteObject, GetDeviceCaps, GetTextExtentExPointW, GetTextMetricsW, SelectObject, TextOutW, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
    DEFAULT_PITCH, FW_NORMAL, HORZRES, LOGPIXELSY, OUT_DEFAULT_PRECIS, PROOF_QUALITY, TEXTMETRICW, VERTRES,
};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::Storage::Xps::{EndDoc, EndPage, StartDocW, StartPage, DOCINFOW};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};

const NO_WINDOW: u32 = 0x0800_0000;

pub fn musescore() -> Option<PathBuf> {
    program(&[r"MuseScore 4\bin\MuseScore4.exe", r"MuseScore Studio 4\bin\MuseScore4.exe", r"MuseScore 3\bin\MuseScore3.exe"])
}

fn program(apps: &[&str]) -> Option<PathBuf> {
    let roots = [std::env::var("ProgramFiles").ok(), std::env::var("ProgramFiles(x86)").ok()];
    roots.iter().flatten().flat_map(|r| apps.iter().map(move |a| Path::new(r).join(a))).find(|p| p.is_file())
}

pub fn libreoffice() -> Option<PathBuf> {
    program(&[r"LibreOffice\program\soffice.exe"])
}

pub fn audiveris() -> Option<PathBuf> {
    program(&[r"Audiveris\Audiveris.exe", r"Audiveris\bin\Audiveris.exe"])
}

pub fn options(path: &Path) -> Vec<Target> {
    let tools = convert::Tools { musescore: musescore().is_some(), office: libreoffice().is_some(), omr: audiveris().is_some() };
    convert::options(path, &tools)
}

fn downloads() -> PathBuf {
    std::env::var("USERPROFILE").map(|h| Path::new(&h).join("Downloads")).unwrap_or_else(|_| std::env::temp_dir())
}

pub fn init_thread() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

pub fn run(src: &Path, target: Target) -> Result<PathBuf, String> {
    fn fail(what: &'static str) -> impl Fn(windows::core::Error) -> String {
        move |e| format!("{what} ({})", e.message())
    }
    match target {
        Target::Png | Target::Jpg | Target::Tiff | Target::Bmp => {
            let mut img = load_image(src).map_err(fail(t("이미지를 읽지 못했어요.")))?;
            if matches!(target, Target::Jpg | Target::Bmp) {
                img.flatten_white();
            }
            let bytes = encode_wic(&img, target).map_err(fail(t("이미지를 저장하지 못했어요.")))?;
            convert::write_beside(src, target.ext(), &downloads(), &bytes)
        }
        Target::Gif => {
            let img = load_image(src).map_err(fail(t("이미지를 읽지 못했어요.")))?;
            convert::write_beside(src, "gif", &downloads(), &convert::encode_gif(&[img], 0)?)
        }
        Target::Pdf => {
            let img = load_image(src).map_err(fail(t("이미지를 읽지 못했어요.")))?;
            convert::write_beside(src, "pdf", &downloads(), &convert::pdf_from_image(&img))
        }
        Target::VideoGif => {
            let frames = video_frames(src).map_err(fail(t("동영상을 읽지 못했어요.")))?;
            let gif = convert::encode_gif(&frames, (100.0 / convert::GIF_FPS).round() as u16)?;
            convert::write_beside(src, "gif", &downloads(), &gif)
        }
        Target::DocPdf => text_to_pdf(src),
        Target::ScorePdf => score_to_pdf(src),
        Target::Office(ext) => office(src, ext),
        Target::PdfScore => pdf_to_score(src),
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, String> {
        let dir = std::env::temp_dir().join(format!("petquest-{}-{:?}", std::process::id(), std::time::SystemTime::now()).replace([':', ' ', '.'], ""));
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", t("임시 폴더를 만들지 못했어요")))?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn office(src: &Path, ext: &str) -> Result<PathBuf, String> {
    let exe = libreoffice().ok_or(t("LibreOffice가 설치되어 있지 않아요."))?;
    let tmp = Scratch::new()?;
    let from = convert::ext_of(src);
    // Own profile so a LibreOffice window the user has open doesn't swallow the job.
    let profile = convert::file_url(&std::env::temp_dir().join("petquest-libreoffice"));
    let filter = match ext {
        "txt" => "txt:Text (encoded):UTF8",
        "csv" => "csv:Text - txt - csv (StarCalc):44,34,76", // shortcut: first sheet only
        other => other,
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.arg(format!("-env:UserInstallation={profile}")).args(["--headless", "--convert-to", filter, "--outdir"]).arg(&tmp.0);
    if from == "pdf" {
        cmd.arg("--infilter=writer_pdf_import");
    }
    if from == "csv" {
        cmd.arg("--infilter=CSV:44,34,76");
    }
    cmd.arg(src).creation_flags(NO_WINDOW).status().map_err(|e| format!("{}: {e}", t("LibreOffice를 실행하지 못했어요")))?;
    let made = convert::find_ext(&tmp.0, ext).ok_or(if from == "hwp" { t("이 HWP는 열 수 없어요 (HWP 97만 지원).") } else { t("LibreOffice가 변환하지 못했어요.") })?;
    convert::write_beside(src, ext, &downloads(), &std::fs::read(made).map_err(|e| e.to_string())?)
}

// PDF sheet music -> MusicXML (Audiveris OMR) -> .mscz (MuseScore).
fn pdf_to_score(src: &Path) -> Result<PathBuf, String> {
    let (omr, exe) = audiveris().zip(musescore()).ok_or(t("Audiveris와 MuseScore가 필요해요."))?;
    let tmp = Scratch::new()?;
    std::process::Command::new(omr).args(["-batch", "-export", "-output"]).arg(&tmp.0).arg("--").arg(src).creation_flags(NO_WINDOW).status().map_err(|e| format!("{}: {e}", t("Audiveris를 실행하지 못했어요")))?;
    let xml = convert::find_ext(&tmp.0, "mxl").ok_or(t("악보를 인식하지 못했어요."))?; // shortcut: first movement only
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("악보");
    let out = convert::unique_path(src.parent().unwrap_or(&downloads()), stem, "mscz");
    // MuseScore 4 can abort after saving, so the output file decides success.
    std::process::Command::new(exe).arg("-o").arg(&out).arg(&xml).creation_flags(NO_WINDOW).status().map_err(|e| format!("{}: {e}", t("MuseScore를 실행하지 못했어요")))?;
    if out.is_file() {
        Ok(out)
    } else {
        Err(t("MuseScore가 악보를 만들지 못했어요.").into())
    }
}

fn factory() -> windows::core::Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn load_image(path: &Path) -> windows::core::Result<Image> {
    unsafe {
        let f = factory()?;
        let decoder = f.CreateDecoderFromFilename(&HSTRING::from(path.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let frame = decoder.GetFrame(0)?;
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(&frame, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let (mut w, mut h) = (0u32, 0u32);
        conv.GetSize(&mut w, &mut h)?;
        let mut px = vec![0u8; w as usize * h as usize * 4];
        conv.CopyPixels(std::ptr::null(), w * 4, &mut px)?;
        Ok(Image { w: w as usize, h: h as usize, px })
    }
}

fn encode_wic(img: &Image, target: Target) -> windows::core::Result<Vec<u8>> {
    let container: GUID = match target {
        Target::Jpg => GUID_ContainerFormatJpeg,
        Target::Tiff => GUID_ContainerFormatTiff,
        Target::Bmp => GUID_ContainerFormatBmp,
        _ => GUID_ContainerFormatPng,
    };
    let tmp = std::env::temp_dir().join(format!("petquest-convert-{}-{}.{}", std::process::id(), img.px.len(), target.ext()));
    unsafe {
        let f = factory()?;
        {
            let stream = f.CreateStream()?;
            stream.InitializeFromFilename(&HSTRING::from(tmp.as_os_str()), GENERIC_WRITE.0)?;
            let encoder = f.CreateEncoder(&container, std::ptr::null())?;
            encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
            let (mut frame, mut props) = (None, None);
            encoder.CreateNewFrame(&mut frame, &mut props)?;
            let frame = frame.ok_or_else(windows::core::Error::empty)?;
            frame.Initialize(props.as_ref())?;
            frame.SetSize(img.w as u32, img.h as u32)?;
            let mut format = if matches!(target, Target::Jpg | Target::Bmp) { GUID_WICPixelFormat24bppBGR } else { GUID_WICPixelFormat32bppBGRA };
            frame.SetPixelFormat(&mut format)?;
            let bitmap = f.CreateBitmapFromMemory(img.w as u32, img.h as u32, &GUID_WICPixelFormat32bppRGBA, img.w as u32 * 4, &img.px)?;
            let conv = f.CreateFormatConverter()?;
            conv.Initialize(&bitmap, &format, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            frame.WriteSource(&conv, std::ptr::null())?;
            frame.Commit()?;
            encoder.Commit()?;
        }
    }
    let bytes = std::fs::read(&tmp).map_err(|_| windows::core::Error::empty());
    let _ = std::fs::remove_file(&tmp);
    bytes
}

fn video_frames(path: &Path) -> windows::core::Result<Vec<Image>> {
    unsafe {
        MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
        let result = read_video(path);
        let _ = MFShutdown();
        result
    }
}

unsafe fn read_video(path: &Path) -> windows::core::Result<Vec<Image>> {
    let mut attrs: Option<IMFAttributes> = None;
    MFCreateAttributes(&mut attrs, 1)?;
    let attrs = attrs.ok_or_else(windows::core::Error::empty)?;
    attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
    let reader = MFCreateSourceReaderFromURL(&HSTRING::from(path.as_os_str()), &attrs)?;
    let stream = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
    let wanted = MFCreateMediaType()?;
    wanted.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    wanted.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
    reader.SetCurrentMediaType(stream, None, &wanted)?;
    let actual = reader.GetCurrentMediaType(stream)?;
    let size = actual.GetUINT64(&MF_MT_FRAME_SIZE)?;
    let (w, h) = ((size >> 32) as usize, (size & 0xFFFF_FFFF) as usize);
    let stride = actual.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|s| s as i32).unwrap_or(w as i32 * 4);

    let step = (10_000_000.0 / convert::GIF_FPS) as i64;
    let end = (convert::GIF_SECONDS * 10_000_000.0) as i64;
    let mut next = 0i64;
    let mut frames = Vec::new();
    loop {
        let (mut flags, mut time, mut sample) = (0u32, 0i64, None);
        reader.ReadSample(stream, 0, None, Some(&mut flags), Some(&mut time), Some(&mut sample))?;
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 || time >= end {
            break;
        }
        let Some(sample) = sample else { continue };
        if time < next {
            continue;
        }
        next += step;
        let buffer = sample.ConvertToContiguousBuffer()?;
        let (mut ptr, mut len) = (std::ptr::null_mut(), 0u32);
        buffer.Lock(&mut ptr, None, Some(&mut len))?;
        let data = std::slice::from_raw_parts(ptr, len as usize);
        let mut px = vec![0u8; w * h * 4];
        for y in 0..h {
            let row = if stride < 0 { (h - 1 - y) * (-stride) as usize } else { y * stride as usize };
            for x in 0..w {
                let s = row + x * 4;
                if s + 3 > data.len() {
                    break;
                }
                let d = (y * w + x) * 4;
                px[d..d + 4].copy_from_slice(&[data[s + 2], data[s + 1], data[s], 255]);
            }
        }
        buffer.Unlock()?;
        frames.push(Image { w, h, px }.fit(convert::GIF_MAX_SIDE));
    }
    if frames.is_empty() {
        return Err(windows::core::Error::empty());
    }
    Ok(frames)
}

fn text_to_pdf(src: &Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(src).map_err(|e| format!("{} ({e})", t("문서를 읽지 못했어요.")))?;
    let text = decode_text(&bytes);
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("문서");
    let dir = src.parent().map(Path::to_path_buf).filter(|d| std::fs::metadata(d).is_ok_and(|m| !m.permissions().readonly())).unwrap_or_else(downloads);
    let out = convert::unique_path(&dir, stem, "pdf");
    unsafe {
        let dc = CreateDCW(w!("WINSPOOL"), w!("Microsoft Print to PDF"), PCWSTR::null(), None);
        if dc.is_invalid() {
            return Err(t("'Microsoft Print to PDF' 프린터가 없어서 PDF를 만들 수 없어요.").into());
        }
        let name = HSTRING::from(stem);
        let output = HSTRING::from(out.as_os_str());
        let info = DOCINFOW { cbSize: std::mem::size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(name.as_ptr()), lpszOutput: PCWSTR(output.as_ptr()), ..Default::default() };
        if StartDocW(dc, &info) <= 0 {
            let _ = DeleteDC(dc);
            return Err(t("PDF 만들기를 시작하지 못했어요.").into());
        }
        let (page_w, page_h, dpi) = (GetDeviceCaps(dc, HORZRES), GetDeviceCaps(dc, VERTRES), GetDeviceCaps(dc, LOGPIXELSY));
        let margin = dpi * 7 / 10;
        let font = CreateFontW(
            -(11 * dpi / 72), 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32,
            PROOF_QUALITY.0 as u32, DEFAULT_PITCH.0 as u32, w!("Malgun Gothic"),
        );
        let mut tm = TEXTMETRICW::default();
        let max_w = page_w - margin * 2;
        let mut y = margin;
        let _ = StartPage(dc);
        let old = SelectObject(dc, font);
        let _ = GetTextMetricsW(dc, &mut tm);
        let line_h = tm.tmHeight + tm.tmExternalLeading + dpi / 30;
        for para in text.lines() {
            let mut chars: Vec<u16> = para.replace('\t', "    ").encode_utf16().collect();
            loop {
                if y + line_h > page_h - margin {
                    let _ = EndPage(dc);
                    let _ = StartPage(dc);
                    SelectObject(dc, font);
                    y = margin;
                }
                let mut fit = 0i32;
                let mut size = Default::default();
                let _ = GetTextExtentExPointW(dc, PCWSTR(chars.as_ptr()), chars.len() as i32, max_w, Some(&mut fit), None, &mut size);
                let mut n = (fit.max(1) as usize).min(chars.len());
                if n < chars.len() {
                    if let Some(space) = chars[..n].iter().rposition(|&c| c == b' ' as u16).filter(|&s| s > 0) {
                        n = space + 1;
                    }
                }
                let _ = TextOutW(dc, margin, y, &chars[..n]);
                y += line_h;
                chars.drain(..n);
                if chars.is_empty() {
                    break;
                }
            }
        }
        SelectObject(dc, old);
        let _ = DeleteObject(font);
        let _ = EndPage(dc);
        let ok = EndDoc(dc) > 0;
        let _ = DeleteDC(dc);
        if !ok {
            return Err(t("PDF를 저장하지 못했어요.").into());
        }
    }
    for _ in 0..50 {
        if out.is_file() {
            return Ok(out);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Err(t("PDF를 저장하지 못했어요.").into())
}

fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

fn score_to_pdf(src: &Path) -> Result<PathBuf, String> {
    let exe = musescore().ok_or(t("MuseScore가 설치되어 있지 않아요."))?;
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("악보");
    let out = convert::unique_path(src.parent().unwrap_or(&downloads()), stem, "pdf");
    // MuseScore 4 can abort after saving, so the output file decides success.
    std::process::Command::new(exe).arg("-o").arg(&out).arg(src).creation_flags(NO_WINDOW).status().map_err(|e| format!("{}: {e}", t("MuseScore를 실행하지 못했어요")))?;
    if out.is_file() {
        Ok(out)
    } else {
        Err(t("MuseScore가 PDF를 만들지 못했어요.").into())
    }
}

pub fn reveal(path: &Path) {
    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn();
}
