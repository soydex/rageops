use crate::collectors::CollectorContext;
use anyhow::Result;
use chrono::{DateTime, Utc};
use rageops_core::{ForumAnnouncement, RadarEvent};
use serde::Deserialize;

const ANNOUNCEMENTS_URL: &str = "https://forum.cfx.re/c/cfxre-announcements/66.json";
const SERVER_DEV_URL: &str = "https://forum.cfx.re/c/server-development/35.json";
const LATEST_URL: &str = "https://forum.cfx.re/latest.json";

const WEIGHTED_KEYWORDS: &[(&str, u32)] = &[
    ("gta 6", 6),
    ("gta vi", 6),
    ("sixm", 6),
    ("project rome", 6),
    ("leonida", 5),
    ("enhanced", 4),
    ("gen9", 4),
    ("cfx-server", 4),
    ("cfx server", 4),
    ("marketplace", 3),
    ("onesync", 3),
    ("fxserver", 3),
    ("artifact", 3),
    ("txadmin", 2),
    ("rockstar", 2),
    ("native", 2),
    ("pure mode", 2),
    (".net 10", 3),
    ("dotnet", 2),
    ("io_uring", 3),
];

#[derive(Debug, Deserialize)]
struct DiscourseFeed {
    topic_list: Option<DiscourseTopicList>,
}

#[derive(Debug, Deserialize)]
struct DiscourseTopicList {
    topics: Vec<DiscourseTopic>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum DiscourseTag {
    Name(String),
    Object { name: String },
}

impl DiscourseTag {
    fn into_name(self) -> String {
        match self {
            Self::Name(s) => s,
            Self::Object { name } => name,
        }
    }
}

#[derive(Debug, Deserialize)]
struct DiscourseTopic {
    id: i64,
    title: String,
    slug: String,
    created_at: String,
    tags: Option<Vec<DiscourseTag>>,
}

pub async fn collect(ctx: &CollectorContext) -> Result<u64> {
    let mut inserted = 0u64;

    for (category, url, notify_threshold, min_store_score) in [
        ("announcements", ANNOUNCEMENTS_URL, 0u32, 0u32),
        ("server-development", SERVER_DEV_URL, 4u32, 3u32),
        ("latest", LATEST_URL, 6u32, 4u32),
    ] {
        let feed: DiscourseFeed = ctx
            .client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let topics = feed.topic_list.map(|l| l.topics).unwrap_or_default();
        for topic in topics {
            let tags: Vec<String> = topic
                .tags
                .unwrap_or_default()
                .into_iter()
                .map(DiscourseTag::into_name)
                .collect();
            let (score, matched) = score_topic(&topic.title, &tags);
            if score < min_store_score {
                continue;
            }

            let created_at = DateTime::parse_from_rfc3339(&topic.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());

            let item = ForumAnnouncement {
                topic_id: topic.id,
                title: topic.title,
                slug: topic.slug.clone(),
                url: format!("https://forum.cfx.re/t/{}/{}", topic.slug, topic.id),
                category: category.to_string(),
                tags,
                relevance_score: score,
                matched_keywords: matched,
                created_at,
                discovered_at: Utc::now(),
            };

            if ctx.db.insert_announcement_if_new(&item)? {
                let _ = ctx.events.send(RadarEvent::NewAnnouncement(item.clone()));
                if item.relevance_score >= notify_threshold {
                    ctx.notifier.notify_announcement(&item).await;
                }
                inserted += 1;
            }
        }
    }

    Ok(inserted)
}

pub fn score_topic(title: &str, tags: &[String]) -> (u32, Vec<String>) {
    let mut corpus = title.to_ascii_lowercase();
    for tag in tags {
        corpus.push(' ');
        corpus.push_str(&tag.to_ascii_lowercase());
    }

    let mut score = 0u32;
    let mut matched = Vec::new();
    for (kw, weight) in WEIGHTED_KEYWORDS {
        if corpus.contains(kw) {
            score += *weight;
            matched.push((*kw).to_string());
        }
    }

    (score, matched)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_enhanced_and_sixm_topics_high() {
        let (score, matched) = score_topic(
            "FiveM Enhanced Gen9 cfx-server update & GTA VI roadmap",
            &["onesync".to_string()],
        );
        assert!(score >= 15);
        assert!(matched.contains(&"gta vi".to_string()));
        assert!(matched.contains(&"enhanced".to_string()));
    }
}
