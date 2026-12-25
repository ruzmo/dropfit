# DropFit

[Download the latest release](https://github.com/ruzmo/dropfit/releases/latest/download/DropFit-Windows-x64.zip)

Make a JPEG fit an upload limit, offline. One image at a time, no installation or account.

[![DropFit reduces a sample image from 259.6 KB to a 49.9 KB JPEG for a 50 KB upload limit.](assets/preview-4k.png)](assets/preview-4k.png)

<details>
<summary>More screenshots</summary>

<img src="assets/start.png" width="47%" alt="Drop an image into DropFit"> <img src="assets/result.png" width="47%" alt="Sample result below 50 KB">

</details>

## Windows x64

Extract the Windows ZIP and open **DropFit.exe**. The app is unsigned and needs a working OpenGL driver.

1. Choose a size preset or edit the KB field. For a custom size, press Enter or click **Fit to limit** after choosing a file.
2. Drop a JPEG or PNG into the window or choose **Try a sample**. Click **Original** and **JPEG** to compare previews.
3. Click **Save JPEG** and pick a new filename. DropFit refuses to overwrite files.

Use **50 KB** with the sample to see a dimension change. Hover over the green size line to read the exact byte count. Each preset starts over from the source image.

## How it works

DropFit encodes locally and checks that the JPEG is strictly below the limit. One KB is 1,000 bytes. It tries quality 94, then searches down to quality 64. If that still exceeds the limit, it resizes proportionally and retries. A photo already within the limit may produce a larger output than its original. A strict limit can reduce detail significantly.

Still images only, up to 100 MB, 40 megapixels and 32,000 pixels per side. Output is an 8-bit lossy JPEG. Rotation is applied before export. Transparent pixels are blended over white, and source metadata and color profiles are not copied. Keep the original. This tool controls file size only. Check any separate pixel or format requirements on the destination website.

## Source

With a stable Rust toolchain and a Windows linker, run **cargo test --release --locked** and **cargo build --release --locked**. The executable is under target/release. Original code and artwork are MIT licensed. The UI uses eframe and egui-phosphor. The image crate handles JPEG and PNG. Third-party components keep their own licenses.

