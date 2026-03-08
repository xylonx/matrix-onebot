pub struct MatrixClient {
    homeserver: Option<String>,
    as_token: Option<String>,
    users: Vec<String>,
    domain: Option<String>,
    bot_username: Option<String>,
}

// Replaced by matrix sdk client
impl MatrixClient {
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
