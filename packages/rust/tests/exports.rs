use qqbot_sdk_rs::{
    MediaTarget, MessageBuilder, MessageRequest, Result, binding_api::MediaTargetInput,
    binding_message, segment,
};

#[test]
fn binding_helpers_use_sdk_types() -> Result<()> {
    let target = MediaTargetInput::new("group".into(), "group-id".into());
    assert!(matches!(target.target()?, MediaTarget::Group("group-id")));

    let request: MessageRequest = binding_message::build_request(vec!["hello".into()])?;
    let expected = MessageBuilder::new().build([segment::text("hello")])?;
    assert_eq!(request.content, expected.content);
    Ok(())
}
