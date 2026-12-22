use crate::error::AuthError;
use crate::pkce::PkcePair;
use crate::token::{SecretString, TokenSet};

pub use crate::token::RefreshPolicy;

#[derive(Clone)]
pub struct AuthIo {
    pub http: reqwest::Client,
    #[cfg(not(target_family = "wasm"))]
    pub runtime: Option<std::sync::Arc<tokio::runtime::Runtime>>,
}

impl AuthIo {
    #[cfg(not(target_family = "wasm"))]
    pub async fn drive<F: Future + Send + 'static>(&self, fut: F) -> F::Output
    where
        F::Output: Send,
    {
        match &self.runtime {
            Some(runtime) => runtime
                .spawn(fut)
                .await
                .expect("auth runtime task panicked"),
            None => fut.await,
        }
    }

    // why: reqwest fetch futures bottom out in JsFuture (Rc-based, !Send), so wasm takes no Send bound.
    #[cfg(target_family = "wasm")]
    pub async fn drive<F: Future>(&self, fut: F) -> F::Output {
        fut.await
    }
}

#[derive(Clone)]
pub struct FlowLaunch {
    pub authorize_url: String,
    pub state: SecretString,
    pub pkce: Option<PkcePair>,
    pub redirect_uri: String,
}

pub struct RedirectParams {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub error_description: Option<String>,
}

impl RedirectParams {
    pub fn from_url(raw: &str) -> Result<Self, AuthError> {
        let url =
            url::Url::parse(raw).map_err(|err| AuthError::InvalidRedirect(err.to_string()))?;
        let mut params = Self {
            code: None,
            state: None,
            error: None,
            error_description: None,
        };
        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                "code" => params.code = Some(value.into_owned()),
                "state" => params.state = Some(value.into_owned()),
                "error" => params.error = Some(value.into_owned()),
                "error_description" => params.error_description = Some(value.into_owned()),
                _ => {}
            }
        }
        Ok(params)
    }
}

#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
pub trait AuthProvider: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn refresh_policy(&self) -> RefreshPolicy;
    async fn start_flow(&self, http: reqwest::Client) -> Result<FlowLaunch, AuthError>;
    async fn complete_callback(
        &self,
        http: reqwest::Client,
        redirect: RedirectParams,
        launch: &FlowLaunch,
    ) -> Result<TokenSet, AuthError>;
    async fn refresh(
        &self,
        http: reqwest::Client,
        refresh_token: &str,
    ) -> Result<TokenSet, AuthError>;
    async fn revoke(&self, http: reqwest::Client, access_token: &str) -> Result<(), AuthError>;
}

#[cfg(test)]
#[path = "provider.test.rs"]
mod provider_test;
