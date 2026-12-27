//! One explicit send, one WinHTTP POST, no redirects or ambient credentials.
//! The worker is never passed a journal, a foreground window or a transcript.
use super::wide;
use lumi::chat::{LocalContext, Provider, parse_reply};
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use windows_sys::Win32::Networking::WinHttp::*;
use zeroize::{Zeroize, Zeroizing};

type Reply = Result<String, &'static str>;
struct Handle(*mut c_void);
impl Handle {
    fn checked(ptr: *mut c_void) -> Result<Self, &'static str> {
        if ptr.is_null() {
            Err("无法建立会话，请检查模型地址。")
        } else {
            Ok(Self(ptr))
        }
    }
    fn option(&self, id: u32, value: u32) -> Result<(), &'static str> {
        // SAFETY: options used here accept a pointer to one DWORD.
        if unsafe { WinHttpSetOption(self.0, id, (&value as *const u32).cast(), 4) } == 0 {
            Err("无法应用隐私设置，已取消请求。")
        } else {
            Ok(())
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
pub fn send(
    provider: &Provider,
    text: &str,
    context: &LocalContext,
    cancel: &Arc<AtomicBool>,
) -> Reply {
    let cancelled = || {
        if cancel.load(Ordering::Acquire) {
            Err("本次请求已取消。")
        } else {
            Ok(())
        }
    };
    cancelled()?;
    let body = context.body(provider, text)?;
    let d = &provider.destination;
    let host = wide(&d.host);
    let path = wide(&d.path);
    let mut headers = Zeroizing::new(
        "Content-Type: application/json; charset=utf-8\r\nAccept: application/json\r\n".to_owned(),
    );
    if !provider.token.is_empty() {
        headers.push_str("Authorization: Bearer ");
        headers.push_str(&provider.token);
        headers.push_str("\r\n");
    }
    let header = Zeroizing::new(wide(&headers));
    let mut output = Zeroizing::new(Vec::with_capacity(4096));
    // SAFETY: WinHTTP is synchronous on this worker thread. Handles are
    // owned and released in reverse creation order. Request buffers outlive
    // WinHttpReceiveResponse. No OS certificate checks are disabled.
    unsafe {
        let session = Handle::checked(WinHttpOpen(
            wide(concat!("LUMI/", env!("CARGO_PKG_VERSION"))).as_ptr(),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            null(),
            null(),
            0,
        ))?;
        if WinHttpSetTimeouts(session.0, 5000, 7000, 9000, 45000) == 0 {
            return Err("网络超时设置失败。");
        }
        let connection = Handle::checked(WinHttpConnect(session.0, host.as_ptr(), d.port, 0))?;
        let request = Handle::checked(WinHttpOpenRequest(
            connection.0,
            wide("POST").as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            if d.tls { WINHTTP_FLAG_SECURE } else { 0 },
        ))?;
        request.option(
            WINHTTP_OPTION_REDIRECT_POLICY,
            WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
        )?;
        request.option(
            WINHTTP_OPTION_DISABLE_FEATURE,
            WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION,
        )?;
        cancelled()?;
        if WinHttpSendRequest(
            request.0,
            header.as_ptr(),
            (header.len() - 1) as u32,
            body.as_ptr().cast(),
            body.len() as u32,
            body.len() as u32,
            0,
        ) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return Err("连接失败或超时，检查服务地址和模型是否运行。");
        }
        let mut code = 0u32;
        let mut len = 4u32;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut code as *mut u32).cast(),
            &mut len,
            null_mut(),
        ) == 0
        {
            return Err("服务未返回有效状态。");
        }
        match code {
            200..=299 => (),
            300..=399 => return Err("为保护密钥和消息，已拒绝重定向。"),
            401 | 403 => return Err("服务拒绝访问，请检查密钥与模型权限。"),
            404 => return Err("未找到接口或模型，检查地址与模型名。"),
            429 => return Err("服务暂时限流，请稍后再试。"),
            _ => return Err("服务未能完成请求，未重试或转发。"),
        }
        let start = std::time::Instant::now();
        let mut chunk = [0u8; 4096];
        loop {
            cancelled()?;
            if start.elapsed().as_secs() > 50 {
                return Err("读取超时。");
            }
            let mut read = 0;
            if WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), 4096, &mut read) == 0 {
                return Err("接收回复时连接中断。");
            }
            if read == 0 {
                break;
            }
            if output.len() + read as usize > 262144 {
                return Err("回复过大，已停止读取。");
            }
            output.extend_from_slice(&chunk[..read as usize]);
            chunk.zeroize();
        }
    }
    cancelled()?;
    parse_reply(&output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumi::chat::Mode;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        time::Duration,
    };

    fn exercise(redirect: bool, continuous: bool) -> Reply {
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let origin = format!("http://{}", server.local_addr().unwrap());
        let provider = Provider::new(
            Mode::Local,
            &origin,
            "localtest",
            "fake-test-token".to_string().into(),
        )
        .unwrap();
        server.set_nonblocking(true).unwrap();
        let worker = std::thread::spawn(move || {
            let start = std::time::Instant::now();
            let mut client = loop {
                if let Ok((s, _)) = server.accept() {
                    break s;
                }
                assert!(
                    start.elapsed() < Duration::from_secs(6),
                    "no loopback request received"
                );
                std::thread::sleep(Duration::from_millis(10));
            };
            // Winsock may inherit the nonblocking listener mode. A successful
            // accept does not imply that the headers or body are ready yet.
            client.set_nonblocking(false).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            let mut pending = Vec::new();
            let mut chunk = [0; 2048];
            loop {
                let n = client.read(&mut chunk).unwrap();
                assert_ne!(n, 0, "client closed before a complete request");
                assert!(pending.len() + n <= 65536, "unexpected test request size");
                pending.extend_from_slice(&chunk[..n]);
                let request = String::from_utf8_lossy(&pending);
                if let Some((h, body)) = request.split_once("\r\n\r\n")
                    && let Ok(json) = serde_json::from_str::<serde_json::Value>(body)
                {
                    assert!(h.starts_with("POST /v1/chat/completions HTTP/1.1"));
                    assert!(
                        h.to_lowercase()
                            .contains("authorization: bearer fake-test-token")
                    );
                    let messages = json["messages"].as_array().unwrap();
                    assert_eq!(messages.last().unwrap()["content"], "一束光");
                    assert_eq!(messages.len(), if continuous { 4 } else { 2 });
                    if continuous {
                        assert_eq!(messages[1]["content"], "刚才的问题");
                        assert_eq!(messages[2]["role"], "assistant");
                        assert_eq!(messages[2]["content"], "刚才的答案");
                    }
                    assert_eq!(json.as_object().unwrap().len(), 3);
                    assert!(!body.contains("fake-test-token"));
                    break;
                }
            }
            let body = r#"{"choices":[{"message":{"content":"收到"}}]}"#;
            let response = if redirect {
                format!(
                    "HTTP/1.1 307 Temporary Redirect\r\nLocation: {origin}/redirected\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
                )
            } else {
                format!(
                    "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\nContent-Type: application/json\r\n\r\n{body}",
                    body.len()
                )
            };
            client.write_all(response.as_bytes()).unwrap();
        });
        let mut context = LocalContext::default();
        if continuous {
            context.enable(&provider);
        }
        context.completed(&provider, "刚才的问题", "刚才的答案");
        let reply = send(
            &provider,
            "一束光",
            &context,
            &Arc::new(AtomicBool::new(false)),
        );
        worker.join().unwrap();
        reply
    }
    #[test]
    fn loopback_roundtrip() {
        assert_eq!(exercise(false, false).unwrap(), "收到");
    }
    #[test]
    fn loopback_opted_in_context() {
        assert_eq!(exercise(false, true).unwrap(), "收到");
    }
    #[test]
    fn redirect_denied() {
        assert!(exercise(true, false).unwrap_err().contains("重定向"));
    }
}
