use super::EventEnvelope;
use serde_json::Value;
use std::borrow::Cow;

fn value_at<'a>(data: &'a Value, path: &[&str]) -> Option<Cow<'a, str>> {
    path.iter()
        .try_fold(data, |value, key| value.get(*key))
        .and_then(|value| match value {
            Value::Null => None,
            Value::String(value) if value.is_empty() => None,
            Value::Array(value) if value.is_empty() => None,
            Value::Object(value) if value.is_empty() => None,
            Value::String(value) => Some(Cow::Borrowed(value.as_str())),
            value => Some(Cow::Owned(value.to_string())),
        })
}

/// 从多个官方字段候选中取得第一个可用值。
fn first_value<'a>(data: &'a Value, paths: &[&[&str]]) -> Option<Cow<'a, str>> {
    paths.iter().find_map(|path| value_at(data, path))
}

/// 格式化 ID，缺失显示为“未知”。
fn label_value(value: Option<Cow<'_, str>>) -> Cow<'_, str> {
    value.unwrap_or(Cow::Borrowed("未知"))
}

fn group_change(data: &Value, display_name: &str, detail: &str) -> String {
    let group = label_value(value_at(data, &["group_openid"]));
    let operator = label_value(value_at(data, &["op_member_openid"]));
    format!("[{display_name} ({group})-操作者({operator})] : {detail}")
}

/// 将官方事件转换为单行业务日志。
pub(super) fn format(envelope: &EventEnvelope, display_name: &str) -> String {
    let data = &envelope.data;
    let content = data
        .get("content")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("[无文本内容]");

    match envelope.name.as_str() {
        "GROUP_AT_MESSAGE_CREATE" | "GROUP_MESSAGE_CREATE" => {
            let group_openid = label_value(value_at(data, &["group_openid"]));
            let member_openid = label_value(first_value(
                data,
                &[
                    &["author", "member_openid"],
                    &["author", "user_openid"],
                    &["author", "id"],
                ],
            ));
            format!("[群消息 ({group_openid})-用户({member_openid})] : {content}")
        }
        "C2C_MESSAGE_CREATE" => {
            let user_openid = label_value(first_value(
                data,
                &[
                    &["author", "user_openid"],
                    &["user_openid"],
                    &["author", "id"],
                ],
            ));
            format!("[单聊消息 ({user_openid})] : {content}")
        }
        "MESSAGE_CREATE" | "AT_MESSAGE_CREATE" => {
            let guild_id = label_value(value_at(data, &["guild_id"]));
            let channel_id = label_value(value_at(data, &["channel_id"]));
            let user_id = label_value(value_at(data, &["author", "id"]));
            format!("[频道消息 ({guild_id})-子频道({channel_id})-用户({user_id})] : {content}")
        }
        "DIRECT_MESSAGE_CREATE" => {
            let guild_id = label_value(value_at(data, &["guild_id"]));
            let user_id = label_value(value_at(data, &["author", "id"]));
            format!("[频道私信 ({guild_id})-用户({user_id})] : {content}")
        }
        "FRIEND_ADD" | "FRIEND_DEL" => {
            let openid = label_value(value_at(data, &["openid"]));
            let action = if envelope.name == "FRIEND_ADD" {
                "好友已添加"
            } else {
                "好友已删除"
            };
            format!("[{display_name} ({openid})] : {action}")
        }
        "C2C_MSG_RECEIVE" | "C2C_MSG_REJECT" => {
            let openid = label_value(value_at(data, &["openid"]));
            let action = if envelope.name == "C2C_MSG_RECEIVE" {
                "已开启主动消息接收"
            } else {
                "已关闭主动消息接收"
            };
            format!("[单聊消息接收 ({openid})] : {action}")
        }
        "GROUP_MEMBER_ADD" | "GROUP_MEMBER_REMOVE" => {
            let group = label_value(value_at(data, &["group_openid"]));
            let member = label_value(first_value(
                data,
                &[&["member_openid"], &["user_openid"], &["user_id"]],
            ));
            let action = if envelope.name == "GROUP_MEMBER_ADD" {
                "新成员加入群聊"
            } else {
                "成员退出群聊"
            };
            format!("[{} ({group})-用户({member})] : {action}", display_name)
        }
        "GROUP_ADD_ROBOT" | "GROUP_DEL_ROBOT" => {
            let action = if envelope.name == "GROUP_ADD_ROBOT" {
                "机器人已加入群聊"
            } else {
                "机器人已退出群聊"
            };
            group_change(data, display_name, action)
        }
        "GROUP_BOT_PROACTIVE_MSG_CHANGE" => {
            let state = match data.get("allow_proactive_msg").and_then(Value::as_bool) {
                Some(true) => "已开启",
                Some(false) => "已关闭",
                None => "未知",
            };
            group_change(data, display_name, state)
        }
        "GROUP_BOT_RECV_SCOPE_CHANGE" => {
            let previous = label_value(value_at(data, &["previous_recv_msg_setting"]));
            let current = label_value(value_at(data, &["recv_msg_setting"]));
            group_change(data, display_name, &format!("{previous} → {current}"))
        }
        "GROUP_MEMBER_ROLE_CHANGE" => {
            let member = label_value(value_at(data, &["member_openid"]));
            let previous = label_value(value_at(data, &["previous_member_role"]));
            let current = label_value(value_at(data, &["member_role"]));
            group_change(
                data,
                display_name,
                &format!("成员({member}) {previous} → {current}"),
            )
        }
        "GROUP_BOT_PERMISSION_CHANGE" => {
            let count = data
                .get("changes")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            group_change(data, display_name, &format!("变更了{count}项权限"))
        }
        "GROUP_MSG_RECEIVE" | "GROUP_MSG_REJECT" => {
            let action = if envelope.name == "GROUP_MSG_RECEIVE" {
                "已开启群主动消息接收"
            } else {
                "已关闭群主动消息接收"
            };
            group_change(data, display_name, action)
        }
        "GROUP_JOIN_REQUEST" => {
            let group = label_value(value_at(data, &["group_openid"]));
            let member = label_value(value_at(data, &["member_openid"]));
            let username = value_at(data, &["username"]).unwrap_or(Cow::Borrowed("用户"));
            format!("[入群申请 ({group})-用户({member})] : {username}申请加入群聊")
        }
        "SUBSCRIBE_MESSAGE_STATUS" => {
            let group = value_at(data, &["group_openid"]);
            let user = value_at(data, &["openid"]);
            let target = match (group, user) {
                (Some(group), Some(user)) => format!("群({group})-用户({user})"),
                (Some(group), None) => format!("群({group})"),
                (None, Some(user)) => format!("用户({user})"),
                (None, None) => "未知".into(),
            };
            let count = data
                .get("result")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            format!("[订阅消息授权 ({target})] : 收到{count}项授权状态变更")
        }
        "INTERACTION_CREATE" => {
            let scene = value_at(data, &["scene"]);
            let interaction = if let Some(button) = first_value(
                data,
                &[
                    &["data", "resolved", "button_id"],
                    &["data", "resolved", "button_data"],
                ],
            ) {
                format!("点击了按钮({button})")
            } else if let Some(scope) =
                value_at(data, &["data", "resolved", "authorize_data", "scope"])
            {
                format!("提交了授权({scope})")
            } else if let Some(action) = value_at(data, &["data", "resolved", "action"]) {
                format!("触发了操作({action})")
            } else if let Some(feedback) = value_at(data, &["data", "resolved", "feedback_opt"]) {
                format!("提交了反馈({feedback})")
            } else {
                "触发了互动".into()
            };
            let (kind, target, user) = match scene.as_deref() {
                Some("group") => (
                    "群互动",
                    label_value(value_at(data, &["group_openid"])),
                    label_value(first_value(
                        data,
                        &[&["group_member_openid"], &["data", "resolved", "user_id"]],
                    )),
                ),
                Some("guild") => (
                    "频道互动",
                    Cow::Owned(format!(
                        "{}-子频道({})",
                        label_value(value_at(data, &["guild_id"])),
                        label_value(value_at(data, &["channel_id"]))
                    )),
                    label_value(value_at(data, &["data", "resolved", "user_id"])),
                ),
                _ => (
                    "单聊互动",
                    label_value(value_at(data, &["user_openid"])),
                    label_value(value_at(data, &["data", "resolved", "user_id"])),
                ),
            };
            format!("[{kind} ({target})-用户({user})] : {interaction}")
        }
        "GUILD_CREATE" | "GUILD_UPDATE" | "GUILD_DELETE" => {
            let guild = label_value(value_at(data, &["id"]));
            let operator = label_value(value_at(data, &["op_user_id"]));
            let name = value_at(data, &["name"]).unwrap_or(Cow::Borrowed("未命名频道"));
            format!("[{} ({guild})-操作者({operator})] : {name}", display_name)
        }
        "CHANNEL_CREATE" | "CHANNEL_UPDATE" | "CHANNEL_DELETE" => {
            let guild = label_value(value_at(data, &["guild_id"]));
            let channel = label_value(first_value(data, &[&["id"], &["channel_id"]]));
            let operator = label_value(value_at(data, &["op_user_id"]));
            let name = value_at(data, &["name"]).unwrap_or(Cow::Borrowed("未命名子频道"));
            format!(
                "[{} ({guild})-子频道({channel})-操作者({operator})] : {name}",
                display_name
            )
        }
        "GUILD_MEMBER_ADD" | "GUILD_MEMBER_UPDATE" | "GUILD_MEMBER_REMOVE" => {
            let guild = label_value(value_at(data, &["guild_id"]));
            let user = label_value(value_at(data, &["user", "id"]));
            let operator = label_value(value_at(data, &["op_user_id"]));
            let nick = value_at(data, &["nick"]);
            let detail = nick.map_or_else(String::new, |nick| format!(" : {nick}"));
            format!(
                "[{} ({guild})-用户({user})-操作者({operator})]{detail}",
                display_name
            )
        }
        "MESSAGE_DELETE" | "PUBLIC_MESSAGE_DELETE" | "DIRECT_MESSAGE_DELETE" => {
            let guild = label_value(value_at(data, &["guild_id"]));
            let channel = label_value(value_at(data, &["channel_id"]));
            let message = label_value(first_value(data, &[&["id"], &["message_id"]]));
            format!(
                "[{} ({guild})-子频道({channel})-消息({message})] : 消息已撤回",
                display_name
            )
        }
        "MESSAGE_REACTION_ADD" | "MESSAGE_REACTION_REMOVE" => {
            let guild = label_value(value_at(data, &["guild_id"]));
            let channel = label_value(value_at(data, &["channel_id"]));
            let user = label_value(value_at(data, &["user_id"]));
            let message = label_value(value_at(data, &["target", "id"]));
            let emoji = label_value(first_value(data, &[&["emoji", "name"], &["emoji", "id"]]));
            format!(
                "[{} ({guild})-子频道({channel})-用户({user})] : 消息({message})表情({emoji})",
                display_name
            )
        }
        "MESSAGE_AUDIT_PASS" | "MESSAGE_AUDIT_REJECT" => {
            let guild = label_value(value_at(data, &["guild_id"]));
            let channel = label_value(value_at(data, &["channel_id"]));
            let message = label_value(value_at(data, &["message_id"]));
            format!(
                "[{} ({guild})-子频道({channel})-消息({message})] : 审核完成",
                display_name
            )
        }
        "FORUM_THREAD_CREATE"
        | "FORUM_THREAD_UPDATE"
        | "FORUM_THREAD_DELETE"
        | "FORUM_POST_CREATE"
        | "FORUM_POST_DELETE"
        | "FORUM_REPLY_CREATE"
        | "FORUM_REPLY_DELETE"
        | "FORUM_PUBLISH_AUDIT_RESULT" => {
            let guild = label_value(value_at(data, &["guild_id"]));
            let channel = label_value(value_at(data, &["channel_id"]));
            let user = label_value(value_at(data, &["author_id"]));
            let object = first_value(
                data,
                &[
                    &["thread_info", "thread_id"],
                    &["post_info", "post_id"],
                    &["reply_info", "reply_id"],
                    &["thread_id"],
                    &["post_id"],
                    &["reply_id"],
                ],
            )
            .unwrap_or(Cow::Borrowed("未知"));
            format!(
                "[{} ({guild})-子频道({channel})-用户({user})] : 对象({object})",
                display_name
            )
        }
        "AUDIO_START" | "AUDIO_FINISH" | "AUDIO_ON_MIC" | "AUDIO_OFF_MIC" => {
            let guild = label_value(value_at(data, &["guild_id"]));
            let channel = label_value(value_at(data, &["channel_id"]));
            let user = label_value(first_value(data, &[&["user_id"], &["user_openid"]]));
            format!(
                "[{} ({guild})-子频道({channel})-用户({user})] : 音频状态已变更",
                display_name
            )
        }
        "READY" => format!(
            "[网关就绪] : 会话({})",
            label_value(value_at(data, &["session_id"]))
        ),
        "RESUMED" => "[网关恢复连接] : 会话已恢复".into(),
        _ => format!("[{display_name}] : 官方事件已触发"),
    }
}
