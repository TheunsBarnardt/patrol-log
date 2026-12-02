use async_trait::async_trait;
use patrol_log_shared::HttpTransport;

#[derive(Clone, Default)]
pub struct PlatformHttp;

#[async_trait(?Send)]
impl HttpTransport for PlatformHttp {
    async fn send(
        &self,
        method: &str,
        url: &str,
        headers: Vec<(String, String)>,
        body: Option<String>,
    ) -> Result<(u16, String), String> {
        #[cfg(feature = "web")]
        {
            use gloo_net::http::{Method, Request, RequestBuilder};
            let mut builder: RequestBuilder = match method {
                "GET" => Request::get(url),
                "POST" => Request::post(url),
                "DELETE" => Request::delete(url),
                "PUT" => Request::put(url),
                "PATCH" => RequestBuilder::new(url).method(Method::PATCH),
                other => return Err(format!("unsupported method {other}")),
            };
            for (k, v) in headers {
                builder = builder.header(&k, &v);
            }
            let resp = if let Some(b) = body {
                builder.body(b).map_err(|e| e.to_string())?.send().await
            } else {
                builder.send().await
            }
            .map_err(|e| e.to_string())?;
            let status = resp.status();
            let text = resp.text().await.map_err(|e| e.to_string())?;
            Ok((status, text))
        }
        #[cfg(all(feature = "native", not(feature = "web")))]
        {
            let client = reqwest::Client::new();
            let mut req = match method {
                "GET" => client.get(url),
                "POST" => client.post(url),
                "PATCH" => client.patch(url),
                "DELETE" => client.delete(url),
                "PUT" => client.put(url),
                other => return Err(format!("unsupported method {other}")),
            };
            for (k, v) in headers {
                req = req.header(k, v);
            }
            if let Some(b) = body {
                req = req.body(b);
            }
            let resp = req.send().await.map_err(|e| e.to_string())?;
            let status = resp.status().as_u16();
            let text = resp.text().await.map_err(|e| e.to_string())?;
            Ok((status, text))
        }
        #[cfg(not(any(feature = "web", feature = "native")))]
        {
            let _ = (method, url, headers, body);
            Err("no platform http feature enabled".into())
        }
    }
}
