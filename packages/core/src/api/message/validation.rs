use super::{
    MessageTarget,
    request::{Markdown, RequestBody},
};
use crate::{Result, SdkError};
use serde_json::Value;

/// 在发送时将便捷字段写入 markdown 对象。
fn apply_force_verify_image_resource(request: &mut RequestBody<'_>) -> Result<()> {
    if let Some(force_verify) = request.force_verify_image_resource
        && let Some(Markdown::Original(value)) = &request.markdown
    {
        let object = value.as_object().ok_or_else(|| {
            SdkError::InvalidInput(
                "markdown 必须是官方对象，才能设置 force_verify_image_resource".into(),
            )
        })?;
        request.markdown = Some(Markdown::WithVerification(object, force_verify));
    }
    Ok(())
}

pub(super) fn set_reply_ids<'a, T: From<&'a str>>(
    msg_id: &mut Option<T>,
    event_id: &mut Option<T>,
    reply_msg_id: Option<&'a str>,
    reply_event_id: Option<&'a str>,
) {
    // 事件可能同时携带两个 ID，此时优先回复消息。
    if let Some(id) = reply_msg_id {
        *msg_id = Some(id.into());
        *event_id = None;
    } else if let Some(id) = reply_event_id {
        *msg_id = None;
        *event_id = Some(id.into());
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Attachment {
    None,
    PendingMedia,
    ChannelFile,
}

pub(super) fn normalize_request(
    target: MessageTarget<'_>,
    channel_only_content: bool,
    attachment: Attachment,
    request: &mut RequestBody<'_>,
) -> Result<()> {
    if let Some(card) = &request.card {
        card.validate()?;
    }
    let content = request.content.unwrap_or_default();
    let markdown = request
        .markdown
        .as_ref()
        .and_then(|markdown| match markdown {
            Markdown::Original(value) => value.get("content"),
            Markdown::WithVerification(object, _) => object.get("content"),
        })
        .and_then(Value::as_str)
        .unwrap_or_default();
    let has_tag = |tag: &str| content.contains(tag) || markdown.contains(tag);
    if has_tag("<qqbot-at-everyone")
        && !matches!(target, MessageTarget::Group(_) | MessageTarget::Channel(_))
    {
        return Err(SdkError::InvalidInput(
            "<qqbot-at-everyone /> 仅支持群聊或文字子频道".into(),
        ));
    }
    if has_tag("<qqbot-at-user")
        && !(matches!(target, MessageTarget::Channel(_))
            || matches!(target, MessageTarget::Group(_)) && !content.contains("<qqbot-at-user"))
    {
        return Err(SdkError::InvalidInput(
            "用户提及仅支持文字子频道，或群聊 Markdown".into(),
        ));
    }
    if has_tag("<qqbot-cmd-enter")
        && (!matches!(target, MessageTarget::C2c(_)) || content.contains("<qqbot-cmd-enter"))
    {
        return Err(SdkError::InvalidInput("回车指令仅支持单聊 Markdown".into()));
    }
    if content.contains("<qqbot-cmd-input") {
        return Err(SdkError::InvalidInput("参数指令仅支持 Markdown".into()));
    }
    if request.msg_id.is_some() && request.event_id.is_some() {
        return Err(SdkError::InvalidInput(
            "msg_id 与 event_id 必须二选一".into(),
        ));
    }
    if request.msg_id.is_none() && request.msg_seq.is_some() {
        return Err(SdkError::InvalidInput(
            "msg_seq 只能与 msg_id 一起使用".into(),
        ));
    }
    let has_media = request.media.is_some() || attachment == Attachment::PendingMedia;
    match target {
        MessageTarget::C2c(_) => {
            if channel_only_content {
                return Err(SdkError::InvalidInput(
                    "@用户、@全体、表情和子频道链接是频道内嵌格式，不能用于单聊".into(),
                ));
            }
            if request.image.is_some() || request.embed.is_some() {
                return Err(SdkError::InvalidInput(
                    "单聊支持文本、Markdown、Ark、输入状态、富媒体和图文卡片消息".into(),
                ));
            }
            if request.markdown.is_some() && request.content.is_some() {
                return Err(SdkError::InvalidInput(
                    "发送 Markdown 时 content 必须为空".into(),
                ));
            }
            if request.force_verify_image_resource.is_some() && request.markdown.is_none() {
                return Err(SdkError::InvalidInput(
                    "force_verify_image_resource 只能与 Markdown 消息一起使用".into(),
                ));
            }
            let Some(primary) = primary_type(request, has_media) else {
                return Err(SdkError::InvalidInput(
                    "单聊消息必须且只能包含 content、markdown、ark、input_notify、media、card 之一"
                        .into(),
                ));
            };
            if let Some(msg_type) = request.msg_type
                && !matches!(msg_type, 0 | 2 | 3 | 6 | 7 | 8)
            {
                return Err(SdkError::InvalidInput(
                    "单聊 msg_type 只能是 0、2、3、6、7 或 8".into(),
                ));
            }
            if request.msg_type.is_some_and(|msg_type| msg_type != primary) {
                return Err(SdkError::InvalidInput(
                    "单聊 msg_type 与消息内容字段不匹配".into(),
                ));
            }
            if request.is_wakeup.is_some()
                && (request.msg_id.is_some() || request.event_id.is_some())
            {
                return Err(SdkError::InvalidInput(
                    "is_wakeup 不能与 msg_id/event_id 同时使用".into(),
                ));
            }
            if let Some(input) = request.input_notify.as_ref()
                && (input.input_type.is_some_and(|kind| kind != 1)
                    || input
                        .input_second
                        .is_some_and(|seconds| !(1..=60).contains(&seconds)))
            {
                return Err(SdkError::InvalidInput(
                    "input_notify 提供 input_type 时必须为 1，提供 input_second 时必须在 1..=60 内"
                        .into(),
                ));
            }
            if request.input_notify.is_some()
                && (request.content.is_some()
                    || request.markdown.is_some()
                    || has_media
                    || request.keyboard.is_some())
            {
                return Err(SdkError::InvalidInput(
                    "输入状态消息不能同时携带普通消息内容".into(),
                ));
            }
            if request.keyboard.is_some() && request.markdown.is_none() {
                return Err(SdkError::InvalidInput(
                    "单聊 keyboard 必须与 Markdown 消息一起发送".into(),
                ));
            }
            request.msg_type = Some(primary);
        }
        MessageTarget::Group(_) => {
            if channel_only_content {
                return Err(SdkError::InvalidInput(
                    "@用户、@全体、表情和子频道链接是频道内嵌格式，不能用于群聊".into(),
                ));
            }
            if request.image.is_some()
                || request.embed.is_some()
                || request.input_notify.is_some()
                || request.is_wakeup.is_some()
            {
                return Err(SdkError::InvalidInput(
                    "群聊支持文本、Markdown、Ark、富媒体和图文卡片消息".into(),
                ));
            }
            if request.markdown.is_some() && request.content.is_some() {
                return Err(SdkError::InvalidInput(
                    "发送 Markdown 时 content 必须为空".into(),
                ));
            }
            if request.force_verify_image_resource.is_some() && request.markdown.is_none() {
                return Err(SdkError::InvalidInput(
                    "force_verify_image_resource 只能与 Markdown 消息一起使用".into(),
                ));
            }
            let Some(primary) = primary_type(request, has_media) else {
                return Err(SdkError::InvalidInput(
                    "群聊消息必须且只能包含 content、markdown、ark、media、card 之一".into(),
                ));
            };
            if let Some(msg_type) = request.msg_type
                && !matches!(msg_type, 0 | 2 | 3 | 7 | 8)
            {
                return Err(SdkError::InvalidInput(
                    "群聊 msg_type 只能是 0、2、3、7 或 8".into(),
                ));
            }
            if request.msg_type.is_some_and(|msg_type| msg_type != primary) {
                return Err(SdkError::InvalidInput(
                    "群聊 msg_type 与消息内容字段不匹配".into(),
                ));
            }
            if request.keyboard.is_some() && request.markdown.is_none() {
                return Err(SdkError::InvalidInput(
                    "群聊 keyboard 必须与 Markdown 消息一起发送".into(),
                ));
            }
            request.msg_type = Some(primary);
        }
        MessageTarget::Channel(_) | MessageTarget::Dm(_) => {
            if request.force_verify_image_resource.is_some() {
                return Err(SdkError::InvalidInput(
                    "force_verify_image_resource 仅适用于单聊和群聊 Markdown 消息".into(),
                ));
            }
            if request.card.is_some()
                || has_media
                || request.input_notify.is_some()
                || request.is_wakeup.is_some()
            {
                return Err(SdkError::InvalidInput(
                    "频道消息官方不支持 media、card、input_notify 或 is_wakeup".into(),
                ));
            }
            if request.keyboard.is_some() && request.markdown.is_none() {
                return Err(SdkError::InvalidInput(
                    "频道 keyboard 必须与 Markdown 一起发送".into(),
                ));
            }
            let has_other_content = attachment == Attachment::ChannelFile
                || request.content.is_some()
                || request.embed.is_some()
                || request.ark.is_some()
                || request.image.is_some();
            if request.markdown.is_some() && has_other_content {
                return Err(SdkError::InvalidInput(
                    "频道 Markdown 只能与 keyboard 组合，不能同时携带其他内容".into(),
                ));
            }
            if !has_other_content && request.markdown.is_none() {
                return Err(SdkError::InvalidInput(
                    "频道消息必须包含 content、embed、ark、image 或 markdown".into(),
                ));
            }
            // 频道请求不使用 msg_type。
            request.msg_type = None;
            request.msg_seq = None;
        }
    }
    apply_force_verify_image_resource(request)
}

fn primary_type(request: &RequestBody<'_>, has_media: bool) -> Option<u8> {
    let mut types = [
        request.content.as_ref().map(|_| 0),
        request.markdown.as_ref().map(|_| 2),
        request.ark.as_ref().map(|_| 3),
        request.input_notify.as_ref().map(|_| 6),
        has_media.then_some(7),
        request.card.as_ref().map(|_| 8),
    ]
    .into_iter()
    .flatten();
    let primary = types.next()?;
    types.next().is_none().then_some(primary)
}

#[cfg(test)]
mod tests {
    use super::{Attachment, MessageTarget, RequestBody, normalize_request};
    use crate::{Ark, InputNotify, MessageRequest, SdkError};

    #[test]
    fn normalizes_ark_for_users_and_groups() {
        for target in [MessageTarget::C2c("user"), MessageTarget::Group("group")] {
            let input = MessageRequest {
                ark: Some(Ark {
                    template_id: 23,
                    kv: Vec::new(),
                }),
                ..MessageRequest::default()
            };
            let mut request = RequestBody::from(&input);
            normalize_request(target, false, Attachment::None, &mut request).unwrap();
            assert_eq!(request.msg_type, Some(3));

            request.msg_type = Some(0);
            assert!(
                matches!(normalize_request(target, false, Attachment::None, &mut request), Err(SdkError::InvalidInput(message)) if message.contains("msg_type 与消息内容字段不匹配"))
            );
        }
    }

    #[test]
    fn input_status_omits_unspecified_fields() {
        for (input, expected) in [
            (InputNotify::default(), serde_json::json!({})),
            (
                InputNotify {
                    input_type: Some(1),
                    input_second: None,
                },
                serde_json::json!({"input_type": 1}),
            ),
            (
                InputNotify {
                    input_type: None,
                    input_second: Some(60),
                },
                serde_json::json!({"input_second": 60}),
            ),
        ] {
            let input = MessageRequest {
                input_notify: Some(input),
                ..MessageRequest::default()
            };
            let mut request = RequestBody::from(&input);
            normalize_request(
                MessageTarget::C2c("user"),
                false,
                Attachment::None,
                &mut request,
            )
            .unwrap();
            let payload = serde_json::to_value(&request).unwrap();
            assert_eq!(payload["msg_type"], 6);
            assert_eq!(payload["input_notify"], expected);
        }
    }

    #[test]
    fn input_status_is_a_primary_type_for_private_messages() {
        let input = MessageRequest {
            input_notify: Some(InputNotify {
                input_type: Some(1),
                input_second: Some(5),
            }),
            ..MessageRequest::default()
        };
        let mut request = RequestBody::from(&input);
        normalize_request(
            MessageTarget::C2c("user"),
            false,
            Attachment::None,
            &mut request,
        )
        .unwrap();
        assert_eq!(request.msg_type, Some(6));
        assert!(matches!(
            normalize_request(
                MessageTarget::Group("group"),
                false,
                Attachment::None,
                &mut request
            ),
            Err(SdkError::InvalidInput(_))
        ));

        request.content = Some("extra");
        assert!(
            matches!(normalize_request(MessageTarget::C2c("user"), false, Attachment::None, &mut request), Err(SdkError::InvalidInput(message)) if message.contains("必须且只能包含"))
        );
    }
}
