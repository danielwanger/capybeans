use crate::config::{SUPABASE_ANON_KEY, SUPABASE_URL};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    pub email: String,
}

#[derive(Serialize)]
struct Credentials<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
struct AuthResponse {
    access_token: Option<String>,
    refresh_token: Option<String>,
    user: Option<AuthUser>,
}

#[derive(Deserialize)]
struct AuthUser {
    email: Option<String>,
}

#[derive(Deserialize)]
struct AuthError {
    msg: Option<String>,
    message: Option<String>,
    error_description: Option<String>,
}

async fn supabase_auth(
    email: String,
    password: String,
    signup: bool,
) -> Result<Option<AuthSession>, String> {
    let base = SUPABASE_URL.trim_end_matches('/');
    let endpoint = if signup {
        format!("{base}/auth/v1/signup")
    } else {
        format!("{base}/auth/v1/token?grant_type=password")
    };

    let response = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", SUPABASE_ANON_KEY)
        .header("Content-Type", "application/json")
        .json(&Credentials {
            email: &email,
            password: &password,
        })
        .send()
        .await
        .map_err(|e| format!("Could not contact Supabase: {e}"))?;

    if !response.status().is_success() {
        let error = response.json::<AuthError>().await.ok();
        return Err(error
            .and_then(|e| e.message.or(e.msg).or(e.error_description))
            .unwrap_or_else(|| {
                "Authentication failed. Please check your credentials.".to_string()
            }));
    }

    let result = response
        .json::<AuthResponse>()
        .await
        .map_err(|e| format!("Invalid Supabase response: {e}"))?;

    match (result.access_token, result.refresh_token) {
        (Some(access_token), Some(refresh_token)) => Ok(Some(AuthSession {
            access_token,
            refresh_token,
            email: result.user.and_then(|u| u.email).unwrap_or(email),
        })),
        _ if signup => Ok(None), // Email confirmation may be required.
        _ => Err("Supabase did not return an access token.".to_string()),
    }
}

fn is_valid_password(password: &str) -> bool {
    password.chars().count() >= 8
        && password.chars().any(|c| c.is_ascii_uppercase())
        && password.chars().any(|c| c.is_ascii_lowercase())
        && password.chars().any(|c| c.is_ascii_digit())
        && password.chars().any(|c| c.is_ascii_punctuation())
}

pub async fn supabase_logout(access_token: String) {
    let _ = reqwest::Client::new()
        .post(format!(
            "{}/auth/v1/logout",
            SUPABASE_URL.trim_end_matches('/')
        ))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(access_token)
        .send()
        .await;
}

#[component]
pub fn AuthScreen(on_authenticated: EventHandler<AuthSession>) -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm_password = use_signal(String::new);
    let mut is_signedup = use_signal(|| false);
    let mut loading = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut notice = use_signal(|| None::<String>);

    rsx! {
        main { class: "auth-container",
            section { class: "auth-card",
                h1 { "CapyBeans" }
                h2 { if is_signedup() { "Create your account" } else { "Welcome back" } }
                p { "Build better habits, one day at a time." }

                label { r#for: "auth-email", "Email address" }
                input {
                    id: "auth-email",
                    r#type: "email",
                    autocomplete: "email",
                    placeholder: "you@example.com",
                    value: "{email}",
                    oninput: move |e| email.set(e.value()),
                    disabled: loading(),
                }

                label { r#for: "auth-password", "Password" }
                input {
                    id: "auth-password",
                    r#type: "password",
                    autocomplete: if is_signedup() { "new-password" } else { "current-password" },
                    placeholder: "Your password",
                    value: "{password}",
                    oninput: move |e| password.set(e.value()),
                    disabled: loading(),
                }

                if is_signedup() {
                    div { class: "password-requirements",
                        p { "Password requirements:" }
                        ul {
                            li { "Please put at least 8 characters" }
                            li { "Please put one uppercase letter (A-Z)" }
                            li { "Please put at least one lowercase letter (a-z)" }
                            li { "Please put at least one number (0-9)" }
                            li { "Please put at least one special character (e.g. ! @ # $)" }
                        }
                    }

                    label { r#for: "confirm-password", "Confirm your password" }
                    input {
                        id: "confirm-password",
                        r#type: "password",
                        autocomplete: "new-password",
                        placeholder: "Enter your password again",
                        value: "{confirm_password}",
                        oninput: move |e| confirm_password.set(e.value()),
                        disabled: loading(),
                    }
                }

                if let Some(message) = error() {
                    p { class: "auth-error", "{message}" }
                }
                if let Some(message) = notice() {
                    p { class: "auth-success", "{message}" }
                }

                button {
                    class: "primary-button auth-submit",
                    disabled: loading(),
                    onclick: move |_| {
                        let mail = email().trim().to_string();
                        let pass = password();
                        let signup_acc = is_signedup();
                        error.set(None);
                        notice.set(None);
                        if mail.is_empty() || pass.is_empty() {
                            error.set(Some("Enter your email and password.".to_string()));
                            return;
                        }
                        if signup_acc {
                            if !is_valid_password(&pass) {
                                error.set(Some(
                                    "Your password must be at least 8 characters and don't forget uppercase, lowercase, a number and a special character.".to_string()
                                ));
                                return;
                            }
                            if pass != confirm_password() {
                                error.set(Some("Your Passwords are not matching".to_string()));
                                return;
                            }
                        }
                        loading.set(true);
                        spawn(async move {
                            match supabase_auth(mail, pass, signup_acc).await {
                                Ok(Some(session)) => on_authenticated.call(session),
                                Ok(None) => notice.set(Some(
                                    "Account created. Check your email to confirm it, then log in.".to_string()
                                )),
                                Err(message) => error.set(Some(message)),
                            }
                            loading.set(false);
                        });
                    },
                    if loading() { "Please wait..." }
                    else if is_signedup() { "Create account" }
                    else { "Log in" }
                }

                button {
                    class: "auth-toggle",
                    disabled: loading(),
                    onclick: move |_| {
                        is_signedup.set(!is_signedup());
                        error.set(None);
                        notice.set(None);
                        confirm_password.set(String::new());
                    },
                    if is_signedup() { "You've already met Capybara? Come back" }
                    else { "New to CapyBeans? Join the family!" }
                }
            }
        }
    }
}
