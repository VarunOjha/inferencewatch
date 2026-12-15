use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Member,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    Active,
    Pending,
    Disabled,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: Role,
    #[default]
    pub status: UserStatus,
    pub last_seen_at: Option<Timestamp>,
    #[default]
    pub monthly_budget: Decimal,
    #[default]
    pub probes_paused: bool,
    #[serde(skip)]
    pub webhook_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }

    pub fn is_active(&self) -> bool {
        self.status == UserStatus::Active
    }

    pub async fn active_admin_count() -> laravel::Result<u64> {
        User::query()
            .filter(User::role.eq(Role::Admin) & User::status.eq(UserStatus::Active))
            .count()
            .await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Role::Admin))
    }

    pub fn disabled(self) -> Self {
        self.state(|user, _| user.status(UserStatus::Disabled))
    }

    pub fn pending(self) -> Self {
        self.state(|user, _| user.status(UserStatus::Pending))
    }
}
