//! QQ HTTP API 封装。

use bytes::Bytes;
use std::ops::Range;

pub mod bot;
pub mod channel;
pub mod group;
pub mod guild;
pub mod interaction;
pub mod material;
pub mod menu;
pub mod message;
pub mod panel;
pub mod user;
pub mod utility;

pub use bot::BotApi;
pub use channel::ChannelApi;
pub use group::GroupApi;
pub use guild::GuildApi;
pub use interaction::InteractionApi;
pub use material::MaterialApi;
pub use menu::MenuApi;
pub use message::{MediaTarget, MessageApi};
pub use panel::PanelApi;
pub use user::UserApi;
pub use utility::UtilityApi;

fn validate_page_limit(limit: Option<u16>, max: u16) -> crate::Result<()> {
    if limit.is_some_and(|n| !(1..=max).contains(&n)) {
        return Err(crate::SdkError::InvalidInput(format!(
            "每页数量 limit 须在 1 到 {max} 之间"
        )));
    }
    Ok(())
}

enum UploadData<'a> {
    Borrowed(&'a [u8]),
    Shared(Bytes),
}

impl UploadData<'_> {
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Borrowed(data) => data,
            Self::Shared(data) => data,
        }
    }

    fn part(&self, range: Range<usize>) -> Bytes {
        match self {
            Self::Borrowed(data) => Bytes::copy_from_slice(&data[range]),
            Self::Shared(data) => data.slice(range),
        }
    }

    fn into_bytes(self) -> Bytes {
        match self {
            Self::Borrowed(data) => Bytes::copy_from_slice(data),
            Self::Shared(data) => data,
        }
    }
}

pub(crate) fn segment(value: &str) -> urlencoding::Encoded<&str> {
    urlencoding::Encoded::str(value)
}
