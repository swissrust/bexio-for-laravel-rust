use laravel::console::{Console, command};

/// Check the connection to bexio: whose company the token belongs to
#[command("bexio:check")]
pub async fn check(console: &mut Console) -> u8 {
    let bexio = match crate::client().await {
        Ok(bexio) => bexio.fresh(),
        Err(error) => {
            console.error(error.to_string());
            return 1;
        }
    };

    match bexio.company_profile().list().await {
        Ok(profiles) => {
            let company = profiles
                .first()
                .and_then(|profile| profile.name.clone())
                .unwrap_or_else(|| "a company".to_owned());
            console.success(format!("Connected to {company}."));
            0
        }
        Err(error) => {
            console.error(error.to_string());
            if error.is_unauthorized() {
                console.line("A personal access token lasts 60 days. Create a new one on https://developer.bexio.com/pat.");
            }
            1
        }
    }
}
