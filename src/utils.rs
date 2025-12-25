use anyhow::{Result, Context};
use std::path::Path;

/// Fetch content from a URL or read from a local file
pub async fn fetch_content(url_or_path: &str) -> Result<String> {
    // Check if it's a URL
    if url_or_path.starts_with("http://") || url_or_path.starts_with("https://") {
        fetch_from_url(url_or_path).await
    } else {
        // Treat as file path
        fetch_from_file(url_or_path)
    }
}

async fn fetch_from_url(url: &str) -> Result<String> {
    let response = reqwest::get(url)
        .await
        .context("Failed to send HTTP request")?;
    
    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "HTTP request failed with status: {}",
            response.status()
        ));
    }

    let content = response.text()
        .await
        .context("Failed to read response body")?;
    
    Ok(content)
}

fn fetch_from_file(path: &str) -> Result<String> {
    let path = Path::new(path);
    
    if !path.exists() {
        return Err(anyhow::anyhow!("File not found: {}", path.display()));
    }

    std::fs::read_to_string(path)
        .context(format!("Failed to read file: {}", path.display()))
}

/// Resolve a relative URL against a base URL
pub fn resolve_url(base: &str, relative: &str) -> Result<String> {
    // If relative is already absolute, return it
    if relative.starts_with("http://") || relative.starts_with("https://") {
        return Ok(relative.to_string());
    }

    // If base is a file path, handle differently
    if !base.starts_with("http://") && !base.starts_with("https://") {
        let base_path = Path::new(base);
        let parent = base_path.parent()
            .ok_or_else(|| anyhow::anyhow!("Cannot get parent directory"))?;
        let resolved = parent.join(relative);
        return Ok(resolved.to_string_lossy().to_string());
    }

    // Handle URL resolution
    let base_url = url::Url::parse(base)
        .context("Failed to parse base URL")?;
    
    let resolved = base_url.join(relative)
        .context("Failed to resolve relative URL")?;
    
    Ok(resolved.to_string())
}
