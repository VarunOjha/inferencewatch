use laravel::config::Section;

/// Settings for this InferenceWatch instance, read from the environment.
#[derive(Clone, Section)]
pub struct Instance {
    /// Email of the admin created on first boot.
    #[env("IW_ADMIN_EMAIL")]
    pub admin_email: Option<String>,
    /// Password of the admin created on first boot.
    #[env("IW_ADMIN_PASSWORD")]
    pub admin_password: Option<String>,
    /// Who may register until an admin saves a choice: invite, approval or open.
    #[env("IW_SIGNUP_MODE", default = "invite")]
    pub signup_mode: String,
}
