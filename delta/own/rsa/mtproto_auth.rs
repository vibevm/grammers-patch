use super::*;

/// Custom server RSA public key for MTProto 2.0 authorization key generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerRsaKey {
    pub fingerprint: i64,
    pub n: String,
    pub e: String,
}

impl ServerRsaKey {
    pub fn new(fingerprint: i64, n: impl Into<String>, e: impl Into<String>) -> Self {
        Self {
            fingerprint,
            n: n.into(),
            e: e.into(),
        }
    }
}

/// The second step of authorization key generation with optional custom server RSA keys.
///
/// Passing `None` keeps upstream Telegram built-in keys. Passing `Some(keys)` matches only
/// the supplied keys and never falls back to the built-in Telegram keys.
pub fn step2_with_keys(
    data: Step1,
    response: tl::enums::ResPq,
    keys: Option<&[ServerRsaKey]>,
) -> Result<(tl::functions::ReqDhParams, Step2), Error> {
    if TRACE_AUTH_GEN {
        println!("< {}", hex::to_hex(&response.to_bytes()));
    }

    let random_bytes = {
        let mut buffer = [0; 32 + 224];
        getrandom::fill(&mut buffer).expect("failed to generate secure data for auth key");
        buffer
    };

    if TRACE_AUTH_GEN {
        println!("r {}", hex::to_hex(&random_bytes));
    }

    let res = match keys {
        Some(custom_keys) => do_step2_with_keys(data, response, &random_bytes, custom_keys),
        None => do_step2(data, response, &random_bytes),
    };
    if TRACE_AUTH_GEN && let Ok((x, _)) = &res {
        println!("> {}", hex::to_hex(&x.to_bytes()));
    }
    res
}

fn custom_key_for_fingerprint(fingerprint: i64, keys: &[ServerRsaKey]) -> Option<rsa::Key> {
    keys.iter()
        .find(|k| k.fingerprint == fingerprint)
        .and_then(|k| rsa::Key::new(&k.n, &k.e))
}

fn do_step2_with_keys(
    data: Step1,
    response: tl::enums::ResPq,
    random_bytes: &[u8; 32 + 224],
    keys: &[ServerRsaKey],
) -> Result<(tl::functions::ReqDhParams, Step2), Error> {
    let Step1 { nonce } = data;
    let tl::enums::ResPq::Pq(res_pq) = response;

    check_nonce(&res_pq.nonce, &nonce)?;

    if res_pq.pq.len() != 8 {
        return Err(Error::InvalidPqSize {
            size: res_pq.pq.len(),
        });
    }

    let pq = {
        let mut buffer = [0; 8];
        buffer.copy_from_slice(&res_pq.pq);
        u64::from_be_bytes(buffer)
    };

    let (p, q) = factorize(pq);
    let new_nonce = {
        let mut buffer = [0; 32];
        buffer.copy_from_slice(&random_bytes[..32]);
        buffer
    };

    let random_bytes = {
        let mut buffer = [0; 224];
        buffer.copy_from_slice(&random_bytes[32..]);
        buffer
    };

    let p_bytes = {
        let mut buffer = p.to_be_bytes().to_vec();
        if let Some(pos) = buffer.iter().position(|&b| b != 0) {
            buffer = buffer[pos..].to_vec();
        }
        buffer
    };
    let q_bytes = {
        let mut buffer = q.to_be_bytes().to_vec();
        if let Some(pos) = buffer.iter().position(|&b| b != 0) {
            buffer = buffer[pos..].to_vec();
        }
        buffer
    };

    let pq_inner_data = tl::enums::PQInnerData::Data(tl::types::PQInnerData {
        pq: pq.to_be_bytes().to_vec(),
        p: p_bytes.clone(),
        q: q_bytes.clone(),
        nonce,
        server_nonce: res_pq.server_nonce,
        new_nonce,
    })
    .to_bytes();

    let (fingerprint, key) = match res_pq
        .server_public_key_fingerprints
        .iter()
        .copied()
        .find_map(|fp| custom_key_for_fingerprint(fp, keys).map(|k| (fp, k)))
    {
        Some(pair) => pair,
        None => {
            return Err(Error::UnknownFingerprints {
                fingerprints: res_pq.server_public_key_fingerprints.clone(),
            });
        }
    };

    let ciphertext = rsa::encrypt_hashed(&pq_inner_data, &key, &random_bytes);

    Ok((
        tl::functions::ReqDhParams {
            nonce,
            server_nonce: res_pq.server_nonce,
            p: p_bytes,
            q: q_bytes,
            public_key_fingerprint: fingerprint,
            encrypted_data: ciphertext,
        },
        Step2 {
            nonce,
            server_nonce: res_pq.server_nonce,
            new_nonce,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_rsa_keys_reject_telegram_fingerprint_and_accept_custom() {
        let step1_random: [u8; 16] = hex::from_hex("4e44b426241e8b839153122d44585ac6")
            .as_slice()
            .try_into()
            .unwrap();
        let step1_response = hex::from_hex(
            "632416054e44b426241e8b839153122d44585ac665ba0b393e1094329eda2c42d62833030819546f942a11278d00000015c4b51c0300000003268d20df9858b2029f4ba16d109296216be86c022bb4c3",
        );
        let step2_random: [u8; 32 + 224] = hex::from_hex("b9dce68b05ef760fa7edfefeff45aaa8afbac11dc3d333bc3132fd16ab816d63ed93c5bef9d0452add8164a2d5df5804277ee5a06fd4523372707ddbd8106d03766d76fb8bec672bdcddcd225f7766b83663b32a0fda1055175c5582edd10430937666be4fd15510ba5f19aa645973b6e4e9270efac25b58741635fe84dd0af07a4686f750bf34de1073f1e7fa24e9b01a76e537504bd52b8195e5b78c9af2baa982454e1a99eeae0f35944089ad12726d2433a2c18c9698a725364f9c4e939ce4f1aee3891e58b85de90c88cc2eaef5db1841a594c0edc13cb4b7480a7e564fe892f82282d03ed07eb5ceac6644247bb137241166fe194756dfcffd68c6c345")
            .as_slice()
            .try_into()
            .unwrap();

        let custom_fp = 0x1122_3344_5566_7788_i64;
        let custom_key = ServerRsaKey::new(
            custom_fp,
            "29379598170669337022986177149456128565388431120058863768162556424047512191330847455146576344487764408661701890505066208632169112269581063774293102577308490531282748465986139880977280302242772832972539403531316010870401287642763009136156734339538042419388722777357134487746169093539093850251243897188928735903389451772730245253062963384108812842079887538976360465290946139638691491496062099570836476454855996319192747663615955633778034897140982517446405334423701359108810182097749467210509584293428076654573384828809574217079944388301239431309115013843331317877374435868468779972014486325557807783825502498215169806323",
            "65537",
        );

        let (_, data) = do_step1(&step1_random).unwrap();
        let tg_response = tl::enums::ResPq::from_bytes(&step1_response).unwrap();
        let res = do_step2_with_keys(
            data,
            tg_response,
            &step2_random,
            std::slice::from_ref(&custom_key),
        );
        assert!(matches!(res, Err(Error::UnknownFingerprints { .. })));

        let (_, data) = do_step1(&step1_random).unwrap();
        let tg_response = tl::enums::ResPq::from_bytes(&step1_response).unwrap();
        let (req_default, _) = step2_with_keys(data, tg_response, None).unwrap();
        assert_eq!(req_default.public_key_fingerprint, -5595554452916591101);

        let (_, data) = do_step1(&step1_random).unwrap();
        let tl::enums::ResPq::Pq(mut custom_pq) =
            tl::enums::ResPq::from_bytes(&step1_response).unwrap();
        custom_pq.server_public_key_fingerprints = vec![custom_fp];
        let (req_custom, _) = do_step2_with_keys(
            data,
            tl::enums::ResPq::Pq(custom_pq),
            &step2_random,
            std::slice::from_ref(&custom_key),
        )
        .unwrap();
        assert_eq!(req_custom.public_key_fingerprint, custom_fp);
        assert_eq!(req_custom.encrypted_data.len(), 256);
    }
}
