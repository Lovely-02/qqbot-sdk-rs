use qqbot_sdk_core::{
    Media, MediaSource, MessageRequest, MessageSegment, Result, SdkError, segment,
};
use serde_json::json;

#[test]
fn keyboard_groups_owned_buttons_in_order() -> Result<()> {
    let buttons: Vec<_> = (0..6)
        .map(|id| json!({"id": id, "action": {"data": id}}))
        .collect();
    let expected = json!({"rows": [{"buttons": &buttons[..5]}, {"buttons": &buttons[5..]}]});
    let request = MessageRequest::from_segments(buttons.into_iter().map(segment::button))?;
    assert_eq!(request.keyboard.unwrap().content, Some(expected));
    Ok(())
}

#[test]
fn inline_tags_and_command_attributes_keep_the_wire_format() -> Result<()> {
    let request = MessageRequest::from_segments([
        segment::at("42"),
        segment::at_all(),
        segment::at_user("x"),
        segment::face(123),
        segment::link("9"),
    ])?;
    assert_eq!(
        request.content.as_deref(),
        Some(r#"<@!42>@everyone<qqbot-at-user id="x" /><emoji:123><#9>"#)
    );
    for (command, expected) in [
        (
            segment::cmd_enter("雪 &"),
            r#"<qqbot-cmd-enter text="%E9%9B%AA%20%26" />"#,
        ),
        (
            segment::cmd_input("/", None, false),
            r#"<qqbot-cmd-input text="%2F" reference="false" />"#,
        ),
        (
            segment::cmd_input("/", Some(String::new()), true),
            r#"<qqbot-cmd-input text="%2F" show="" reference="true" />"#,
        ),
        (
            segment::cmd_input("/", Some("\"+".into()), false),
            r#"<qqbot-cmd-input text="%2F" show="%22%2B" reference="false" />"#,
        ),
    ] {
        let request = MessageRequest::from_segments([command])?;
        assert_eq!(request.markdown.unwrap()["content"], expected);
    }
    Ok(())
}

#[test]
fn command_limits_count_unicode_characters() -> Result<()> {
    MessageRequest::from_segments([segment::cmd_input(
        "雪".repeat(100),
        Some("雪".repeat(100)),
        false,
    )])?;
    for command in [
        segment::cmd_enter(""),
        segment::cmd_enter("雪".repeat(101)),
        segment::cmd_input("ok", Some("雪".repeat(101)), false),
    ] {
        assert!(matches!(
            MessageRequest::from_segments([command]),
            Err(SdkError::InvalidInput(_))
        ));
    }
    Ok(())
}

#[test]
fn rejects_conflicting_segments_in_either_order() {
    let markdown = segment::markdown("text");
    let command = segment::cmd_enter("/ping");
    for segments in [
        [markdown.clone(), command.clone()],
        [command, markdown.clone()],
        [markdown.clone(), markdown],
    ] {
        assert!(matches!(
            MessageRequest::from_segments(segments),
            Err(SdkError::InvalidInput(reason)) if reason.contains("一个 Markdown")
        ));
    }

    let uploaded = MessageSegment::Media(Media::default());
    let pending = segment::image_bytes(b"image");
    for segments in [
        [pending.clone(), uploaded.clone()],
        [uploaded.clone(), pending.clone()],
        [pending.clone(), pending],
        [uploaded.clone(), uploaded],
    ] {
        assert!(matches!(
            MessageRequest::from_segments(segments),
            Err(SdkError::InvalidInput(reason)) if reason.contains("一个富媒体")
        ));
    }
}

#[test]
fn media_segments_reuse_owned_buffers_and_snapshot_borrowed_bytes() {
    fn buffer(segment: MessageSegment) -> Vec<u8> {
        let MessageSegment::File(media) = segment else {
            panic!("expected a file segment")
        };
        let MediaSource::Bytes(bytes) = media.source else {
            panic!("expected bytes")
        };
        bytes
    }

    let content = "媒体\0";
    let data = content.as_bytes().to_vec();
    let text = String::from(content);
    for (allocation, segment) in [
        (data.as_ptr(), segment::file_bytes(data)),
        (text.as_ptr(), segment::file_bytes(text)),
    ] {
        let bytes = buffer(segment);
        assert_eq!(bytes.as_ptr(), allocation);
        assert_eq!(bytes, content.as_bytes());
    }

    struct Subslice<'a>(&'a [u8]);
    impl AsRef<[u8]> for Subslice<'_> {
        fn as_ref(&self) -> &[u8] {
            &self.0[1..]
        }
    }
    let mut input = *b"media";
    let snapshot = segment::file_bytes(Subslice(&input));
    input.fill(0);
    assert_eq!(buffer(snapshot), b"edia");
}
