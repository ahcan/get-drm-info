use anyhow::{Result, Context};
use quick_xml::events::Event;
use quick_xml::Reader;
use crate::utils;

#[derive(Debug, Clone)]
pub struct WidevineInfo {
    pub scheme: String,
    pub default_kid: Option<String>,
    pub pssh: Option<String>,
}

pub async fn parse_mpd(url: &str) -> Result<Vec<WidevineInfo>> {
    let content = utils::fetch_content(url).await
        .context("Failed to fetch MPD manifest")?;
    
    let mut reader = Reader::from_str(&content);
    reader.trim_text(true);
    
    let mut drm_info = Vec::new();
    let mut buf = Vec::new();
    let mut in_content_protection = false;
    let mut current_scheme = String::new();
    let mut current_kid: Option<String> = None;
    let mut current_pssh: Option<String> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                match e.name().as_ref() {
                    b"ContentProtection" => {
                        in_content_protection = true;
                        current_scheme = String::new();
                        current_kid = None;
                        current_pssh = None;

                        // Extract scheme ID URI
                        for attr in e.attributes() {
                            if let Ok(attr) = attr {
                                match attr.key.as_ref() {
                                    b"schemeIdUri" => {
                                        if let Ok(value) = std::str::from_utf8(&attr.value) {
                                            current_scheme = value.to_string();
                                        }
                                    }
                                    b"cenc:default_KID" | b"default_KID" => {
                                        if let Ok(value) = std::str::from_utf8(&attr.value) {
                                            // Remove dashes and format as hex
                                            let kid = value.replace("-", "");
                                            current_kid = Some(kid);
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    b"cenc:pssh" | b"pssh" => {
                        if in_content_protection {
                            // The PSSH data is in the text content
                            if let Ok(Event::Text(e)) = reader.read_event_into(&mut buf) {
                                if let Ok(text) = e.unescape() {
                                    current_pssh = Some(text.trim().to_string());
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == b"ContentProtection" {
                    in_content_protection = false;
                    
                    // Only add if we found Widevine or CENC scheme
                    if !current_scheme.is_empty() && 
                       (current_scheme.contains("widevine") || 
                        current_scheme.contains("cenc") ||
                        current_scheme.contains("edef8ba9")) {
                        drm_info.push(WidevineInfo {
                            scheme: current_scheme.clone(),
                            default_kid: current_kid.clone(),
                            pssh: current_pssh.clone(),
                        });
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(anyhow::anyhow!("Error parsing XML at position {}: {:?}", reader.buffer_position(), e)),
            _ => {}
        }
        buf.clear();
    }

    Ok(drm_info)
}
