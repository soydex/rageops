use chrono::{DateTime, Utc};
use rageops_core::{ArtifactRecord, ForumAnnouncement, NativeDiff};

struct FeedEntry {
    id: String,
    title: String,
    link: String,
    updated: DateTime<Utc>,
    category: String,
    summary: String,
}

pub fn render_atom_feed(
    site_url: &str,
    artifacts: &[ArtifactRecord],
    diffs: &[NativeDiff],
    announcements: &[ForumAnnouncement],
) -> String {
    let base = site_url.trim_end_matches('/');
    let mut entries: Vec<FeedEntry> = Vec::new();

    for art in artifacts.iter().take(20) {
        let link = art
            .download_url
            .clone()
            .unwrap_or_else(|| format!("{base}/builds/{}", art.build));
        entries.push(FeedEntry {
            id: format!("urn:rageops:artifact:{}", art.id),
            title: format!(
                "[{}] Build {} ({})",
                art.platform.as_str(),
                art.build,
                art.channel
            ),
            link,
            updated: art.discovered_at,
            category: format!("artifact:{}", art.platform.as_str()),
            summary: art
                .summary
                .clone()
                .unwrap_or_else(|| format!("{} {} ({})", art.platform.as_str(), art.build, art.os)),
        });
    }

    for diff in diffs.iter().take(20) {
        let name = diff
            .new_name
            .as_deref()
            .or(diff.old_name.as_deref())
            .unwrap_or(&diff.hash);
        entries.push(FeedEntry {
            id: format!(
                "urn:rageops:native-diff:{}:{}:{}:{}",
                diff.snapshot_id,
                diff.namespace,
                diff.hash,
                diff.kind.as_str()
            ),
            title: format!(
                "[native:{}] {}::{}",
                diff.kind.as_str(),
                diff.namespace,
                name
            ),
            link: format!("{base}/natives/{}/{}", diff.namespace, diff.hash),
            updated: diff.detected_at,
            category: "native-diff".to_string(),
            summary: format!(
                "Old: {} | New: {}",
                diff.old_signature.as_deref().unwrap_or("none"),
                diff.new_signature.as_deref().unwrap_or("none")
            ),
        });
    }

    for post in announcements.iter().take(20) {
        entries.push(FeedEntry {
            id: format!("urn:rageops:forum:{}", post.topic_id),
            title: format!("[cfx.re] {}", post.title),
            link: post.url.clone(),
            updated: post.created_at,
            category: format!("forum:{}", post.category),
            summary: if post.matched_keywords.is_empty() {
                format!("Cfx.re {} topic", post.category)
            } else {
                format!("Keywords: {}", post.matched_keywords.join(", "))
            },
        });
    }

    entries.sort_by_key(|a| std::cmp::Reverse(a.updated));
    entries.truncate(40);

    let feed_updated = entries
        .first()
        .map(|e| e.updated)
        .unwrap_or_else(Utc::now)
        .to_rfc3339();

    let mut xml = String::with_capacity(4096);
    xml.push_str(r#"<?xml version="1.0" encoding="utf-8"?>"#);
    xml.push('\n');
    xml.push_str(r#"<feed xmlns="http://www.w3.org/2005/Atom">"#);
    xml.push('\n');
    xml.push_str("  <title>rageops Radar — Cfx.re, FiveM Enhanced &amp; SixM</title>\n");
    xml.push_str(
        "  <subtitle>Real-time builds, native diffs, and Cfx.re announcements</subtitle>\n",
    );
    xml.push_str(&format!(
        "  <link href=\"{}/feed.xml\" rel=\"self\" type=\"application/atom+xml\"/>\n",
        escape_xml(base)
    ));
    xml.push_str(&format!("  <link href=\"{}/\"/>\n", escape_xml(base)));
    xml.push_str(&format!("  <id>{}/feed.xml</id>\n", escape_xml(base)));
    xml.push_str(&format!("  <updated>{feed_updated}</updated>\n"));

    for entry in entries {
        xml.push_str("  <entry>\n");
        xml.push_str(&format!("    <id>{}</id>\n", escape_xml(&entry.id)));
        xml.push_str(&format!(
            "    <title>{}</title>\n",
            escape_xml(&entry.title)
        ));
        xml.push_str(&format!(
            "    <link href=\"{}\"/>\n",
            escape_xml(&entry.link)
        ));
        xml.push_str(&format!(
            "    <updated>{}</updated>\n",
            entry.updated.to_rfc3339()
        ));
        xml.push_str(&format!(
            "    <category term=\"{}\"/>\n",
            escape_xml(&entry.category)
        ));
        xml.push_str(&format!(
            "    <summary>{}</summary>\n",
            escape_xml(&entry.summary)
        ));
        xml.push_str("  </entry>\n");
    }

    xml.push_str("</feed>\n");
    xml
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rageops_core::Platform;

    #[test]
    fn renders_valid_escaped_atom_xml() {
        let now = Utc::now();
        let art = ArtifactRecord {
            id: "test:b182".into(),
            platform: Platform::FivemEnhanced,
            channel: "early-access".into(),
            build: "b182".into(),
            os: "linux".into(),
            download_url: None,
            txadmin_version: None,
            commit_sha: None,
            summary: Some("Enhanced & <Gen9>".into()),
            discovered_at: now,
        };
        let xml = render_atom_feed("https://radar.soydex.dev", &[art], &[], &[]);
        assert!(xml.contains(r#"<feed xmlns="http://www.w3.org/2005/Atom">"#));
        assert!(xml.contains("Enhanced &amp; &lt;Gen9&gt;"));
        assert!(xml.contains("https://radar.soydex.dev/builds/b182"));
    }
}
