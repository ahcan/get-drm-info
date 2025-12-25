# Get DRM Info

CLI tool để trích xuất thông tin khóa DRM từ manifest Widevine và Fairplay.

## Tính năng

- ✅ Phân tích manifest **Widevine/DASH (MPD)** và trích xuất:
  - Scheme ID URI
  - Key ID (default_KID)
  - PSSH data
  
- ✅ Phân tích manifest **Fairplay/HLS (M3U8)** và trích xuất:
  - Phương thức mã hóa
  - URI khóa
  - AssetID
  - Key format
  - Initialization Vector (IV)

## Cài đặt

Yêu cầu: Rust 1.70 trở lên

```bash
cargo build --release
```

## Sử dụng

### Phân tích Widevine/DASH Manifest

```bash
# Từ URL
cargo run -- widevine --url "https://example.com/manifest.mpd"

# Hoặc dùng file local
cargo run -- widevine --url "./manifest.mpd"
```

### Phân tích Fairplay/HLS Manifest

```bash
# Từ URL
cargo run -- fairplay --url "https://example.com/playlist.m3u8"

# Hoặc dùng file local
cargo run -- fairplay --url "./playlist.m3u8"
```

## Build release

```bash
cargo build --release
```

File executable sẽ nằm trong `target/release/get-drm-info` (hoặc `get-drm-info.exe` trên Windows).

## Ví dụ output

### Widevine
```
=== Widevine/DASH Manifest Analysis ===
URL: https://example.com/manifest.mpd

DRM Information:
Entry 1:
  Scheme: urn:uuid:edef8ba9-79d6-4ace-a3c8-27dcd51d21ed
  Key ID (KID): 1234567890abcdef1234567890axxxxx
  PSSH: AAAANHBzc2gAAAAA7e+LqXnWSs6jyCfc1R0h7QAAABQIARIQEjRWeJCr3...
```

### Fairplay
```
=== Fairplay/HLS Manifest Analysis ===
URL: https://example.com/playlist.m3u8

DRM Information:
Entry 1:
  Method: SAMPLE-AES
  URI: skd://example.com/key
  Key Format: com.apple.streamingkeydelivery
  IV: 1234567890abcdef1234567890abcdef
```

## Dependencies

- `clap` - CLI argument parsing
- `reqwest` - HTTP client
- `quick-xml` - XML parsing for MPD
- `m3u8-rs` - M3U8 parsing for HLS
- `tokio` - Async runtime
- `anyhow` - Error handling
- `colored` - Terminal colors

## License

MIT
