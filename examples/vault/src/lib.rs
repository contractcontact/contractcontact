//! The smallest contract that carries a security contact.
#![no_std]
use soroban_sdk::{contract, contractimpl};

contractcontact_helper::security_contact!(
    contact: "mailto:security@example.org",
    policy: "https://example.org/security",
    expires: "2099-12-31",
);

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    pub fn ping() -> u32 {
        1
    }
}
