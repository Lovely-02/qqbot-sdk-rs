use std::{
    collections::HashMap,
    iter,
    sync::{LazyLock, OnceLock},
};

/// 平台事件和 SDK 事件的订阅主题。Node.js 和 Python 的主题表由此生成。
pub const EVENT_TOPICS: &[(&str, &str)] = &[
    ("GROUP_AT_MESSAGE_CREATE", "message.group"),
    ("GROUP_MESSAGE_CREATE", "message.group"),
    ("C2C_MESSAGE_CREATE", "message.private.friend"),
    ("DIRECT_MESSAGE_CREATE", "message.private.guild"),
    ("AT_MESSAGE_CREATE", "message.guild.at"),
    ("MESSAGE_CREATE", "message.guild.normal"),
    ("FRIEND_POKE", "notice.friend.poke"),
    ("GROUP_POKE", "notice.group.poke"),
    ("FRIEND_ADD", "notice.friend.increase"),
    ("FRIEND_DEL", "notice.friend.decrease"),
    ("C2C_MSG_RECEIVE", "notice.friend.message.receive"),
    ("C2C_MSG_REJECT", "notice.friend.message.reject"),
    ("GROUP_MEMBER_ADD", "notice.group.increase"),
    ("GROUP_MEMBER_REMOVE", "notice.group.decrease"),
    ("GROUP_MEMBER_ROLE_CHANGE", "notice.group.admin"),
    ("GROUP_ADD_ROBOT", "notice.group.bot.add"),
    ("GROUP_DEL_ROBOT", "notice.group.bot.remove"),
    (
        "GROUP_BOT_PROACTIVE_MSG_CHANGE",
        "notice.group.bot.proactive",
    ),
    ("GROUP_BOT_RECV_SCOPE_CHANGE", "notice.group.bot.scope"),
    ("GROUP_BOT_PERMISSION_CHANGE", "notice.group.bot.permission"),
    ("GROUP_JOIN_REQUEST", "request.group.add"),
    ("SUBSCRIBE_MESSAGE_STATUS", "notice.subscription.status"),
    ("GUILD_CREATE", "notice.guild.create"),
    ("GUILD_UPDATE", "notice.guild.update"),
    ("GUILD_DELETE", "notice.guild.delete"),
    ("CHANNEL_CREATE", "notice.channel.create"),
    ("CHANNEL_UPDATE", "notice.channel.update"),
    ("CHANNEL_DELETE", "notice.channel.delete"),
    ("GUILD_MEMBER_ADD", "notice.guild.member.increase"),
    ("GUILD_MEMBER_UPDATE", "notice.guild.member.update"),
    ("GUILD_MEMBER_REMOVE", "notice.guild.member.decrease"),
    ("MESSAGE_DELETE", "notice.guild.recall"),
    ("PUBLIC_MESSAGE_DELETE", "notice.guild.recall"),
    ("DIRECT_MESSAGE_DELETE", "notice.private.guild.recall"),
    ("MESSAGE_REACTION_ADD", "notice.guild.reaction.add"),
    ("MESSAGE_REACTION_REMOVE", "notice.guild.reaction.remove"),
    ("MESSAGE_AUDIT_PASS", "notice.message.audit.pass"),
    ("MESSAGE_AUDIT_REJECT", "notice.message.audit.reject"),
    ("INTERACTION_CREATE", "interaction.create"),
    ("FORUM_THREAD_CREATE", "notice.forum.thread.create"),
    ("FORUM_THREAD_UPDATE", "notice.forum.thread.update"),
    ("FORUM_THREAD_DELETE", "notice.forum.thread.delete"),
    ("FORUM_POST_CREATE", "notice.forum.post.create"),
    ("FORUM_POST_DELETE", "notice.forum.post.delete"),
    ("FORUM_REPLY_CREATE", "notice.forum.reply.create"),
    ("FORUM_REPLY_DELETE", "notice.forum.reply.delete"),
    ("FORUM_PUBLISH_AUDIT_RESULT", "notice.forum.audit"),
    (
        "OPEN_FORUM_THREAD_CREATE",
        "notice.forum.open.thread.create",
    ),
    (
        "OPEN_FORUM_THREAD_UPDATE",
        "notice.forum.open.thread.update",
    ),
    (
        "OPEN_FORUM_THREAD_DELETE",
        "notice.forum.open.thread.delete",
    ),
    ("OPEN_FORUM_POST_CREATE", "notice.forum.open.post.create"),
    ("OPEN_FORUM_POST_DELETE", "notice.forum.open.post.delete"),
    ("OPEN_FORUM_REPLY_CREATE", "notice.forum.open.reply.create"),
    ("OPEN_FORUM_REPLY_DELETE", "notice.forum.open.reply.delete"),
    ("AUDIO_START", "notice.audio.start"),
    ("AUDIO_FINISH", "notice.audio.finish"),
    ("AUDIO_ON_MIC", "notice.audio.mic.on"),
    ("AUDIO_OFF_MIC", "notice.audio.mic.off"),
    (
        "AUDIO_OR_LIVE_CHANNEL_MEMBER_ENTER",
        "notice.audio.member.enter",
    ),
    (
        "AUDIO_OR_LIVE_CHANNEL_MEMBER_EXIT",
        "notice.audio.member.exit",
    ),
    ("READY", "system.online"),
    ("RESUMED", "system.resumed"),
];

struct EventTopic {
    alias: OnceLock<String>,
    topic: &'static str,
}

static TOPICS_BY_EVENT: LazyLock<HashMap<&str, EventTopic>> = LazyLock::new(|| {
    EVENT_TOPICS
        .iter()
        .map(|&(name, topic)| {
            (
                name,
                EventTopic {
                    alias: OnceLock::new(),
                    topic,
                },
            )
        })
        .collect()
});

pub(super) fn subscription_names(
    name: &str,
    message_type: Option<u64>,
) -> impl Iterator<Item = &str> {
    let poke = match (name, message_type) {
        ("C2C_MESSAGE_CREATE", Some(104)) => Some("FRIEND_POKE"),
        ("GROUP_AT_MESSAGE_CREATE" | "GROUP_MESSAGE_CREATE", Some(104)) => Some("GROUP_POKE"),
        _ => None,
    };
    // 戳一戳复用原消息上下文，通用 event 只分发一次。
    (name != "event")
        .then_some("event")
        .into_iter()
        .chain(named_topics(name))
        .chain(poke.into_iter().flat_map(named_topics))
}

fn named_topics(name: &str) -> impl Iterator<Item = &str> {
    let topic = TOPICS_BY_EVENT.get(name);
    let alias = topic.map(|topic| {
        topic
            .alias
            .get_or_init(|| {
                let mut alias = String::with_capacity(name.len());
                for (index, part) in name.split('_').enumerate() {
                    let mut chars = part.chars();
                    if let Some(first) = chars.next() {
                        alias.push(if index == 0 {
                            first.to_ascii_lowercase()
                        } else {
                            first.to_ascii_uppercase()
                        });
                        alias.extend(chars.map(|ch| ch.to_ascii_lowercase()));
                    }
                }
                alias
            })
            .as_str()
    });
    iter::once(name)
        .chain(alias)
        .chain(iter::successors(topic.map(|topic| topic.topic), |name| {
            name.rsplit_once('.').map(|(parent, _)| parent)
        }))
}
