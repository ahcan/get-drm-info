use anyhow::{Result, Context};
use m3u8_rs::*;
use crate::utils;

#[derive(Debug, Clone)]
pub struct FairplayInfo {
    pub method: String,
    pub uri: Option<String>,
    pub asset_id: Option<String>,
    // pub keyformat: Option<String>,
    pub iv: Option<String>,
}

pub async fn parse_m3u8(url: &str) -> Result<Vec<FairplayInfo>> {
    let content = utils::fetch_content(url).await
        .context("Failed to fetch M3U8 manifest")?;
    
    let playlist = parse_playlist_res(content.as_bytes())
        .map_err(|e| anyhow::anyhow!("Failed to parse M3U8: {:?}", e))?;

    let mut drm_info = Vec::new();

    match playlist {
        Playlist::MasterPlaylist(master) => {
            // Master playlist - fetch media playlists from variants to get keys
            println!("  Found master playlist with {} variants", master.variants.len());
            
            for (idx, variant) in master.variants.iter().enumerate() {
                println!("  Fetching variant {} of {}: {}", idx + 1, master.variants.len(), variant.uri);
                
                let media_url = utils::resolve_url(url, &variant.uri)?;
                
                match parse_media_playlist(&media_url).await {
                    Ok(keys) => {
                        drm_info.extend(keys);
                    }
                    Err(e) => {
                        eprintln!("  Warning: Failed to fetch variant {}: {}", variant.uri, e);
                    }
                }
            }
        }
        Playlist::MediaPlaylist(media) => {
            // Media playlist - check for keys in segments
            for segment in media.segments {
                if let Some(key) = segment.key {
                    drm_info.push(extract_key_info(&key));
                }
            }
        }
    }

    // Remove duplicates
    drm_info.sort_by(|a, b| {
        format!("{:?}", a).cmp(&format!("{:?}", b))
    });
    drm_info.dedup_by(|a, b| {
        a.method == b.method && a.uri == b.uri // && a.keyformat == b.keyformat
    });

    Ok(drm_info)
}

async fn parse_media_playlist(url: &str) -> Result<Vec<FairplayInfo>> {
    let content = utils::fetch_content(url).await
        .context("Failed to fetch media playlist")?;
    
    let playlist = parse_playlist_res(content.as_bytes())
        .map_err(|e| anyhow::anyhow!("Failed to parse media playlist: {:?}", e))?;

    let mut drm_info = Vec::new();

    if let Playlist::MediaPlaylist(media) = playlist {
        for segment in media.segments {
            if let Some(key) = segment.key {
                drm_info.push(extract_key_info(&key));
            }
        }
    }

    Ok(drm_info)
}

fn extract_key_info(key: &Key) -> FairplayInfo {
    let asset_id = key.uri.as_ref().and_then(|uri| {
        // Try to extract assetId from query parameters
        if let Some(query_start) = uri.find('?') {
            let query = &uri[query_start + 1..];
            for param in query.split('&') {
                if let Some((k, v)) = param.split_once('=') {
                    if k.eq_ignore_ascii_case("assetId") || k.eq_ignore_ascii_case("asset_id") {
                        return Some(v.to_string());
                    }
                }
            }
        }
        None
    });

    FairplayInfo {
        method: format!("{:?}", key.method),
        uri: key.uri.clone(),
        asset_id,
        // keyformat: key.keyformat.clone(),
        iv: key.iv.as_ref().map(|iv_bytes| {
            hex::encode(iv_bytes)
        }),
    }
}
