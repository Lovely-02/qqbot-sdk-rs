//! QQ HTTP API 封装。

pub mod bot;
pub mod channel;
pub mod group;
pub mod guild;
pub mod interaction;
pub mod material;
pub mod menu;
pub mod message;
pub mod panel;
mod upload;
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

pub(crate) fn segment(value: &str) -> urlencoding::Encoded<&str> {
    urlencoding::Encoded::str(value)
}
