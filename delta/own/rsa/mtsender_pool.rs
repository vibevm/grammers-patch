use super::*;
use crate::sender::connect_with_keys;
use grammers_mtproto::authentication::ServerRsaKey;
use grammers_mtproto::transport::Transport;

pub(super) async fn go<F, A, X>(
    runner: &SenderPoolRunner,
    dc_option: &DcOption,
    transport: F,
    addr: A,
    init_connection: X,
    keys: &[ServerRsaKey],
) -> Result<Sender<Box<dyn Transport + Send>, mtp::Encrypted>, InvocationError>
where
    F: Fn() -> Box<dyn Transport + Send>,
    A: Fn() -> ServerAddr,
    X: tl::RemoteCall<Return = enums::Config>,
{
    let mut sender = if let Some(auth_key) = dc_option.auth_key {
        connect_with_auth(transport(), addr(), auth_key)
            .await
            .map_err(InvocationError::Io)?
    } else {
        connect_with_keys(transport(), addr(), Some(keys)).await?
    };

    let enums::Config::Config(remote_config) = match sender.invoke(&init_connection).await {
        Ok(config) => config,
        Err(InvocationError::Transport(transport::Error::BadStatus { status: 404 })) => {
            sender = connect_with_keys(transport(), addr(), Some(keys)).await?;
            sender.invoke(&init_connection).await?
        }
        Err(e) => return Err(e),
    };

    runner.update_config(remote_config).await?;
    Ok(sender)
}
