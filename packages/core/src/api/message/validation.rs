use super::{
    MediaTarget, MessageTarget,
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

// 单聊和群聊已废弃 Markdown 模板，频道仍有独立的模板协议。
pub(super) fn validate_supported_fields(
    target: MessageTarget<'_>,
    markdown: Option<&Value>,
    keyboard_content: Option<&Value>,
) -> Result<()> {
    if target.media_target().is_some()
        && let Some(markdown) = markdown
        && (markdown.get("template_id").is_some() || markdown.get("custom_template_id").is_some())
    {
        return Err(SdkError::InvalidInput(
            "单聊和群聊已废弃 Markdown 模板，请改用 markdown.content".into(),
        ));
    }
    if let Some(content) = keyboard_content {
        crate::Keyboard::validate_content(content)?;
    }
    Ok(())
}

pub(super) fn normalize_request(
    target: MessageTarget<'_>,
    channel_only_content: bool,
    attachment: Attachment,
    request: &mut RequestBody<'_>,
) -> Result<()> {
    validate_supported_fields(
        target,
        match &request.markdown {
            Some(Markdown::Original(value)) => Some(value),
            _ => None,
        },
        request
            .keyboard
            .and_then(|keyboard| keyboard.content.as_ref()),
    )?;
    if let Some(card) = &request.card {
        card.validate()?;
    }
    if let Some(prompts) = request.suggest_prompt {
        if !matches!(target, MessageTarget::C2c(_))
            || (request.content.is_none() && request.markdown.is_none())
        {
            return Err(SdkError::InvalidInput(
                "suggest_prompt 仅支持单聊文本或 Markdown 消息".into(),
            ));
        }
        crate::SuggestPrompt::validate(prompts)?;
    }
    if let Some(keyboard) = request.keyboard
        && keyboard.id.is_some() == keyboard.content.is_some()
    {
        return Err(SdkError::InvalidInput(
            "keyboard.id 与 keyboard.content 必须二选一".into(),
        ));
    }
    validate_tags(target, request)?;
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
    if let Some(target) = target.media_target() {
        let primary = target.message_type(request, channel_only_content, attachment)?;
        request.msg_type = Some(primary);
        apply_force_verify_image_resource(request)
    } else {
        validate_channel(request, attachment)?;
        // 频道请求不使用 msg_type 或 msg_seq。
        request.msg_type = None;
        request.msg_seq = None;
        Ok(())
    }
}

fn validate_tags(target: MessageTarget<'_>, request: &RequestBody<'_>) -> Result<()> {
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
    // 普通文本不必为每种标签重复扫描整段内容。
    if !content.contains('<') && !markdown.contains('<') {
        return Ok(());
    }
    if matches!(target, MessageTarget::C2c(_) | MessageTarget::Dm(_))
        && (content.contains("<qqbot-at-everyone") || markdown.contains("<qqbot-at-everyone"))
    {
        return Err(SdkError::InvalidInput(
            "<qqbot-at-everyone /> 仅支持群聊或文字子频道".into(),
        ));
    }
    if !matches!(target, MessageTarget::Channel(_))
        && (content.contains("<qqbot-at-user")
            || !matches!(target, MessageTarget::Group(_)) && markdown.contains("<qqbot-at-user"))
    {
        return Err(SdkError::InvalidInput(
            "用户提及仅支持文字子频道，或群聊 Markdown".into(),
        ));
    }
    if content.contains("<qqbot-cmd-enter")
        || !matches!(target, MessageTarget::C2c(_)) && markdown.contains("<qqbot-cmd-enter")
    {
        return Err(SdkError::InvalidInput("回车指令仅支持单聊 Markdown".into()));
    }
    if content.contains("<qqbot-cmd-input") {
        return Err(SdkError::InvalidInput("参数指令仅支持 Markdown".into()));
    }
    Ok(())
}

impl MediaTarget<'_> {
    fn message_type(
        self,
        request: &RequestBody<'_>,
        channel_only_content: bool,
        attachment: Attachment,
    ) -> Result<u8> {
        let scope = match self {
            Self::C2c(_) => "单聊",
            Self::Group(_) => "群聊",
        };
        if channel_only_content {
            return Err(SdkError::InvalidInput(format!(
                "表情和子频道链接是频道内嵌格式，不能用于{scope}"
            )));
        }
        if request.image.is_some()
            || request.embed.is_some()
            || request.ark.is_some()
            || matches!(self, Self::Group(_))
                && (request.input_notify.is_some() || request.is_wakeup.is_some())
        {
            let message = match self {
                Self::C2c(_) => "单聊支持文本、Markdown、输入状态、富媒体和图文卡片消息",
                Self::Group(_) => "群聊支持文本、Markdown、富媒体和图文卡片消息",
            };
            return Err(SdkError::InvalidInput(message.into()));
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
        let has_media = request.media.is_some() || attachment == Attachment::PendingMedia;
        let Some(primary) = primary_type(request, has_media) else {
            let message = match self {
                Self::C2c(_) => {
                    "单聊消息必须且只能包含 content、markdown、input_notify、media、card 之一"
                }
                Self::Group(_) => "群聊消息必须且只能包含 content、markdown、media、card 之一",
            };
            return Err(SdkError::InvalidInput(message.into()));
        };
        if let Some(msg_type) = request.msg_type
            && msg_type != primary
        {
            let message = match self {
                Self::C2c(_) if !matches!(msg_type, 0 | 2 | 6 | 7 | 8) => {
                    "单聊 msg_type 只能是 0、2、6、7 或 8"
                }
                Self::Group(_) if !matches!(msg_type, 0 | 2 | 7 | 8) => {
                    "群聊 msg_type 只能是 0、2、7 或 8"
                }
                Self::C2c(_) => "单聊 msg_type 与消息内容字段不匹配",
                Self::Group(_) => "群聊 msg_type 与消息内容字段不匹配",
            };
            return Err(SdkError::InvalidInput(message.into()));
        }
        if matches!(self, Self::C2c(_)) {
            validate_c2c_options(request)?;
        }
        if request.keyboard.is_some() && request.markdown.is_none() {
            return Err(SdkError::InvalidInput(format!(
                "{scope} keyboard 必须与 Markdown 消息一起发送"
            )));
        }
        Ok(primary)
    }
}

fn validate_c2c_options(request: &RequestBody<'_>) -> Result<()> {
    if request.is_wakeup.is_some() && (request.msg_id.is_some() || request.event_id.is_some()) {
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
            "input_notify 提供 input_type 时必须为 1，提供 input_second 时必须在 1..=60 内".into(),
        ));
    }
    // primary_type 已排除 input_notify 和其他主内容并存的情况。
    if request.input_notify.is_some() && request.keyboard.is_some() {
        return Err(SdkError::InvalidInput(
            "输入状态消息不能同时携带普通消息内容".into(),
        ));
    }
    Ok(())
}

fn validate_channel(request: &RequestBody<'_>, attachment: Attachment) -> Result<()> {
    if request.force_verify_image_resource.is_some() {
        return Err(SdkError::InvalidInput(
            "force_verify_image_resource 仅适用于单聊和群聊 Markdown 消息".into(),
        ));
    }
    if request.card.is_some()
        || request.media.is_some()
        || attachment == Attachment::PendingMedia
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
    Ok(())
}

fn primary_type(request: &RequestBody<'_>, has_media: bool) -> Option<u8> {
    let mut types = [
        request.content.as_ref().map(|_| 0),
        request.markdown.as_ref().map(|_| 2),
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
    use super::*;
    use crate::{MessageRequest, segment};
    use MessageTarget::{C2c, Channel, Dm, Group};
    use serde_json::json;

    fn normalize<'a>(
        target: MessageTarget<'_>,
        request: &'a MessageRequest,
    ) -> Result<RequestBody<'a>> {
        let mut body = RequestBody::from(request);
        normalize_request(target, false, Attachment::None, &mut body)?;
        Ok(body)
    }

    #[test]
    fn infers_type_without_mutating_request() {
        let text = MessageRequest::text("普通文本");
        let markdown = MessageRequest {
            markdown: Some(json!({"content": "图", "force_verify_image_resource": false})),
            force_verify_image_resource: Some(true),
            ..Default::default()
        };
        for target in [C2c("user"), Group("group")] {
            assert_eq!(normalize(target, &text).unwrap().msg_type, Some(0));
            let body = serde_json::to_value(normalize(target, &markdown).unwrap()).unwrap();
            assert_eq!(
                body,
                json!({"msg_type": 2, "markdown": {
                    "content": "图", "force_verify_image_resource": true
                }})
            );
        }
        assert_eq!(text.msg_type, None);
        assert_eq!(
            markdown.markdown.unwrap()["force_verify_image_resource"],
            false
        );
    }

    #[test]
    fn template_deprecation_only_applies_to_group_and_c2c_markdown() {
        for key in ["template_id", "custom_template_id"] {
            let request =
                MessageRequest::from_segments([segment::markdown_value(json!({ (key): "old" }))])
                    .unwrap();
            for target in [Group("g"), C2c("u")] {
                assert!(matches!(
                    normalize(target, &request),
                    Err(SdkError::InvalidInput(_))
                ));
            }
        }
        let params = vec![json!({"key":"title","values":["标题"]})];
        let template =
            MessageRequest::from_segments([segment::markdown_template(7, params.clone())]).unwrap();
        for target in [Channel("c"), Dm("d")] {
            let body = serde_json::to_value(normalize(target, &template).unwrap()).unwrap();
            assert_eq!(body, json!({"markdown":{"template_id":7,"params":params}}));
        }
        for target in [Group("g"), C2c("u")] {
            assert!(matches!(
                normalize(target, &template),
                Err(SdkError::InvalidInput(_))
            ));
        }
        let ark = MessageRequest::from_segments([segment::ark(23, vec![])]).unwrap();
        assert!(normalize(Channel("c"), &ark).is_ok());
        assert!(normalize(C2c("u"), &ark).is_err());
        assert!(normalize(Group("g"), &ark).is_err());
        let keyboard = MessageRequest::from_segments([
            segment::markdown("正文"),
            segment::keyboard("keyboard-id"),
        ])
        .unwrap();
        assert!(normalize(C2c("u"), &keyboard).is_ok());
    }

    #[test]
    fn retired_actions_are_rejected_in_nested_keyboard_rows() {
        for (key, value) in [
            ("click_limit", json!(0)),
            ("at_bot_show_channel_list", json!(false)),
        ] {
            let button = json!({"action": {"type": 2, (key): value}});
            let content = json!({"rows": [
                {"buttons": []},
                {"buttons": [{"action": {"type": 1}}, button]}
            ]});
            assert!(MessageRequest::from_segments([segment::button(button)]).is_err());
            assert!(
                MessageRequest::from_segments([segment::keyboard_content(content.clone())])
                    .is_err()
            );
            let request: MessageRequest = serde_json::from_value(json!({
                "markdown": {"content":"正文"}, "keyboard": {"content": content}
            }))
            .unwrap();
            for target in [Channel("c"), Dm("d"), Group("g"), C2c("u")] {
                assert!(matches!(
                    normalize(target, &request),
                    Err(SdkError::InvalidInput(_))
                ));
            }
        }
    }

    #[test]
    fn suggestions_are_c2c_text_or_markdown_only() {
        for (content, kind) in [(segment::text("正文"), 0), (segment::markdown("正文"), 2)] {
            let message = MessageRequest::from_segments([
                content,
                segment::suggest_prompt("请继续"),
                segment::suggest_prompt("字".repeat(20)),
                segment::suggest_prompt("换个例子"),
            ])
            .unwrap();
            let body = serde_json::to_value(normalize(C2c("u"), &message).unwrap()).unwrap();
            assert_eq!(body["msg_type"], kind);
            assert_eq!(
                body["suggest_prompt"],
                json!([
                    {"text": "请继续"}, {"text": "字".repeat(20)}, {"text": "换个例子"}
                ])
            );
            for target in [Group("g"), Channel("c"), Dm("d")] {
                assert!(normalize(target, &message).is_err());
            }
        }
        let notify = MessageRequest::from_segments([
            segment::input_notify(1, 10),
            segment::suggest_prompt("继续"),
        ])
        .unwrap();
        assert!(normalize(C2c("u"), &notify).is_err());
    }

    #[test]
    fn invalid_suggestions_are_rejected_even_without_segments() {
        use crate::SuggestPrompt;
        for prompts in [
            vec![],
            vec![SuggestPrompt::new("")],
            vec![SuggestPrompt::new("  ")],
            vec![SuggestPrompt::new("字".repeat(21))],
            vec![SuggestPrompt::new("继续"); 4],
        ] {
            let request = MessageRequest {
                suggest_prompt: Some(prompts),
                ..MessageRequest::text("正文")
            };
            assert!(matches!(
                normalize(C2c("u"), &request),
                Err(SdkError::InvalidInput(_))
            ));
        }
        assert!(MessageRequest::from_segments([segment::suggest_prompt(" ")]).is_err());
    }

    #[test]
    fn mention_shortcuts_use_current_tags_and_validation() {
        let request = MessageRequest::from_segments([
            segment::at("u"),
            segment::at("all"),
            segment::at_all(),
        ])
        .unwrap();
        assert_eq!(
            request.content.as_deref(),
            Some("<qqbot-at-user id=\"u\" /><qqbot-at-everyone /><qqbot-at-everyone />")
        );
        assert!(normalize(Channel("c"), &request).is_ok());
        assert!(normalize(Group("g"), &request).is_err());
        assert!(MessageRequest::from_segments([segment::at("bad\"id")]).is_err());
    }

    #[test]
    fn tag_rules_depend_on_target_and_format() {
        let targets = [C2c("u"), Group("g"), Channel("c"), Dm("d")];
        for (tag, text_ok, markdown_ok) in [
            (
                "<qqbot-at-everyone />",
                [false, true, true, false],
                [false, true, true, false],
            ),
            (
                "<qqbot-at-user id=\"u\" />",
                [false, false, true, false],
                [false, true, true, false],
            ),
            (
                "<qqbot-cmd-enter />",
                [false; 4],
                [true, false, false, false],
            ),
            ("<qqbot-cmd-input />", [false; 4], [true; 4]),
        ] {
            let text = MessageRequest::text(format!("前缀 {tag}"));
            let markdown = MessageRequest::from_segments([segment::markdown(tag)]).unwrap();
            for (index, target) in targets.into_iter().enumerate() {
                assert_eq!(
                    normalize(target, &text).is_ok(),
                    text_ok[index],
                    "{target:?} {tag}"
                );
                assert_eq!(
                    normalize(target, &markdown).is_ok(),
                    markdown_ok[index],
                    "{target:?} {tag}"
                );
            }
        }
    }

    #[test]
    fn input_state_is_c2c_only_and_duration_is_bounded() {
        for (seconds, valid) in [(0, false), (1, true), (60, true), (61, false)] {
            let input = MessageRequest::from_segments([segment::input_notify(1, seconds)]).unwrap();
            assert_eq!(normalize(C2c("u"), &input).is_ok(), valid);
            assert!(normalize(Group("g"), &input).is_err());
        }
    }

    #[test]
    fn pending_upload_counts_as_primary_content() {
        let empty = MessageRequest::default();
        for target in [C2c("u"), Group("g")] {
            assert!(normalize(target, &empty).is_err());
            let mut body = RequestBody::from(&empty);
            normalize_request(target, false, Attachment::PendingMedia, &mut body).unwrap();
            assert_eq!(body.msg_type, Some(7));
            body.content = Some("与富媒体冲突");
            assert!(normalize_request(target, false, Attachment::PendingMedia, &mut body).is_err());
        }
    }
}
