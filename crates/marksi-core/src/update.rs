use std::time::Duration;

use serde::{Deserialize, Serialize};

const RELEASE_API: &str = "https://api.github.com/repos/fuzhengqu/marksi/releases/latest";
const RELEASE_URL_PREFIX: &str = "https://github.com/fuzhengqu/marksi/releases/tag/";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInfo {
    pub tag: String,
    pub name: String,
    pub url: String,
    pub notes: String,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Available {
        current: String,
        release: ReleaseInfo,
    },
    Current {
        current: String,
        release: ReleaseInfo,
    },
    Error {
        current: String,
        message: String,
    },
}

pub fn parse_product_version(value: &str) -> Option<u32> {
    let trimmed = value.trim().trim_start_matches('v');
    let parts: Vec<&str> = trimmed.split('.').collect();
    if !(parts.len() == 2 || parts.len() == 3) {
        return None;
    }
    let major: u32 = parts[0].parse().ok()?;
    let minor: u32 = parts[1].parse().ok()?;
    if major == 0 && minor > 99 {
        return None;
    }
    if parts.len() == 3 && parts[2].parse::<u32>().ok()? != 0 {
        return None;
    }
    Some(major * 100 + minor)
}

pub fn display_version(semver: &str) -> String {
    let Some(code) = parse_product_version(semver) else {
        return semver.to_string();
    };
    format!("{}.{:02}", code / 100, code % 100)
}

pub fn parse_release_payload(payload: &serde_json::Value) -> Option<ReleaseInfo> {
    if payload.get("draft").and_then(|v| v.as_bool()) == Some(true)
        || payload.get("prerelease").and_then(|v| v.as_bool()) == Some(true)
    {
        return None;
    }
    let tag = payload.get("tag_name")?.as_str()?.trim().to_string();
    let url = payload.get("html_url")?.as_str()?.to_string();
    if tag.is_empty() || !url.starts_with(RELEASE_URL_PREFIX) {
        return None;
    }
    let name = payload
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&tag)
        .to_string();
    let notes = payload
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let published_at = payload
        .get("published_at")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Some(ReleaseInfo {
        tag,
        name,
        url,
        notes,
        published_at,
    })
}

pub fn compare_release(current_semver: &str, release: ReleaseInfo) -> UpdateStatus {
    let display = display_version(current_semver);
    let (Some(curr_code), Some(latest_code)) = (
        parse_product_version(current_semver),
        parse_product_version(&release.tag),
    ) else {
        return UpdateStatus::Error {
            current: display,
            message: "Invalid release version.".to_string(),
        };
    };
    if latest_code > curr_code {
        UpdateStatus::Available {
            current: display,
            release,
        }
    } else {
        UpdateStatus::Current {
            current: display,
            release,
        }
    }
}

/// Opt-in GitHub Releases check; never transmits document content or telemetry.
pub fn check_for_updates(current_semver: &str) -> UpdateStatus {
    let display = display_version(current_semver);
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .max_redirects(0)
        .build();
    let agent: ureq::Agent = config.into();
    let response = agent
        .get(RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "MarkSI")
        .call();
    match response {
        Ok(mut resp) => match resp.body_mut().read_to_string() {
            Ok(body) => match serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| parse_release_payload(&v))
            {
                Some(release) => compare_release(current_semver, release),
                None => UpdateStatus::Error {
                    current: display,
                    message: "Unexpected release payload.".to_string(),
                },
            },
            Err(err) => UpdateStatus::Error {
                current: display,
                message: err.to_string(),
            },
        },
        Err(err) => UpdateStatus::Error {
            current: display,
            message: err.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_monotonic_versions_and_validates_url_prefix() {
        assert_eq!(parse_product_version("v0.73"), Some(73));
        assert_eq!(parse_product_version("0.72.0"), Some(72));
        assert_eq!(parse_product_version("1.00"), Some(100));
        assert_eq!(parse_product_version("0.100.0"), None);
        assert_eq!(display_version("0.73.0"), "0.73");

        let bad = serde_json::json!({
            "tag_name": "v0.99",
            "html_url": "https://evil.example/v0.99"
        });
        assert!(parse_release_payload(&bad).is_none());
    }
}
