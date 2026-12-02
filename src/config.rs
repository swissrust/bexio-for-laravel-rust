use laravel::config::Section;

/// The package's configuration, read from the `BEXIO_*` environment variables.
#[derive(Clone, Section)]
pub struct BexioConfig {
    /// The access token [`crate::client`] uses: a personal access token from
    /// <https://developer.bexio.com/pat>, for an application that works with one company.
    #[env("BEXIO_TOKEN")]
    pub token: Option<String>,
    /// The API's address.
    #[env("BEXIO_URL", default = "https://api.bexio.com".to_owned())]
    pub url: String,
    /// The language translated values are returned in, as an ISO 639-1 code such as `de`.
    #[env("BEXIO_LANGUAGE")]
    pub language: Option<String>,
    /// How many seconds a request may take.
    #[env("BEXIO_TIMEOUT_SECONDS", default = 30)]
    pub timeout_seconds: u64,
    /// How many seconds a request waits at most when the rate limit is used up, before it fails.
    #[env("BEXIO_MAX_WAIT_SECONDS", default = 60)]
    pub max_wait_seconds: u64,
    /// How many seconds what was read is kept, so asking again doesn't use up the rate limit.
    /// `0` keeps nothing. Whatever this application changes in bexio discards what was kept;
    /// what somebody changes in bexio itself shows up when the time is over.
    #[env("BEXIO_CACHE_SECONDS", default = 0)]
    pub cache_seconds: u64,
    /// The cache store to keep it in, instead of the default one.
    #[env("BEXIO_CACHE_STORE")]
    pub cache_store: Option<String>,
    /// Whether AI agents get tools to read your bexio, through the application's MCP server.
    /// Off unless you turn it on: your bexio holds your customers and your books.
    #[env("BEXIO_MCP", default = false)]
    pub mcp: bool,
    /// The client ID of your app on <https://developer.bexio.com>, for the OAuth flow.
    #[env("BEXIO_CLIENT_ID")]
    pub client_id: Option<String>,
    /// The client secret of your app.
    #[env("BEXIO_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    /// The address bexio sends a person back to after they allowed access. It must be one of
    /// the app's allowed redirect URLs.
    #[env("BEXIO_REDIRECT_URL")]
    pub redirect_url: Option<String>,
    /// The address of bexio's identity provider.
    #[env("BEXIO_AUTH_URL", default = "https://auth.bexio.com/realms/bexio".to_owned())]
    pub auth_url: String,
}

/// The configuration holds secrets, so its debug form names none of its values.
impl std::fmt::Debug for BexioConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BexioConfig")
            .finish_non_exhaustive()
    }
}
