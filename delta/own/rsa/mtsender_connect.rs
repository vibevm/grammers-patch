use super::*;

/// Helper function to [`Sender::connect`] a plain transport and [`generate_auth_key_with_keys`] on it.
pub async fn connect_with_keys<T: Transport>(
    transport: T,
    addr: ServerAddr,
    server_rsa_keys: Option<&[authentication::ServerRsaKey]>,
) -> Result<Sender<T, mtp::Encrypted>, InvocationError> {
    let sender = Sender::connect(transport, mtp::Plain::new(), addr).await?;
    generate_auth_key_with_keys(sender, server_rsa_keys).await
}

/// Uses the input plain sender to carry the Authorization Key generation process with optional
/// custom server RSA public keys, returning an encrypted sender reusing the connection.
pub async fn generate_auth_key_with_keys<T: Transport>(
    mut sender: Sender<T, mtp::Plain>,
    server_rsa_keys: Option<&[authentication::ServerRsaKey]>,
) -> Result<Sender<T, mtp::Encrypted>, InvocationError> {
    info!("generating new authorization key...");
    let (request, data) = authentication::step1()?;
    debug!("gen auth key: sending step 1");
    let response = sender.invoke(&request).await?;
    debug!("gen auth key: starting step 2");
    let (request, data) = authentication::step2_with_keys(data, response, server_rsa_keys)?;
    debug!("gen auth key: sending step 2");
    let response = sender.invoke(&request).await?;
    debug!("gen auth key: starting step 3");
    let (request, data) = authentication::step3(data, response)?;
    debug!("gen auth key: sending step 3");
    let response = sender.invoke(&request).await?;
    debug!("gen auth key: completing generation");
    let auth = authentication::create_key(data, response)?;
    info!("authorization key generated successfully");

    Ok(Sender {
        stream: sender.stream,
        addr: sender.addr,
        state: sender.state.into_encrypted(auth),
        requests: sender.requests,
        next_ping: Instant::now() + PING_DELAY,
    })
}
