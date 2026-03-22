use tracing::debug;

#[derive(Debug, Clone)]
pub struct MatrixClient {
    homeserver: Option<String>,
    as_token: Option<String>,
    users: Vec<String>,
    domain: Option<String>,
    bot_username: Option<String>,

    client: reqwest::Client,
}

// Replaced by matrix sdk client
impl MatrixClient {
    pub async fn send_admin_message(&self, message: String) {
        debug!("Send message to matrix admin room: {message}");
    }

    pub fn new() -> Self {
        Self {
            homeserver: None,
            as_token: None,
            users: vec![],
            domain: None,
            bot_username: None,
            client: reqwest::Client::new(),
        }
    }

    pub fn register_user(&self) {}
    // pub async fn register_admin_ghost(&self);
    //
    // pub fn register_user(&self);
    //
    // pub fn register_room(&self);
    //
    // pub fn add_user_to_room(&self);
    //
    // pub fn remove_user_to_room(&self);
}
