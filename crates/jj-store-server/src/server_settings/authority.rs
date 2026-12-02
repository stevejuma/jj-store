use crate::{config::Config, installation::Identity, policy};
use jj_store_model::PrincipalId;
use jj_store_service::{
    auth::{Clock, Permission, SystemClock},
    server_settings::{Caller, Error},
};
use std::path::{Path, PathBuf};

pub(super) enum Authority {
    Local(crate::capture_management::authority::Authority),
    Operator {
        path: PathBuf,
        policy: policy::PolicyFile,
        identity: Identity,
        infrastructure: serde_json::Value,
    },
}

fn infrastructure(config: &Config) -> Result<serde_json::Value, Error> {
    let mut value = serde_json::to_value(config).map_err(|_| Error::Invalid)?;
    for key in [
        "workflow_hosts",
        "workflow_host",
        "limits",
        "protection",
        "replication",
        "search",
        "agent_capture",
        "remote_agents",
    ] {
        value.as_object_mut().ok_or(Error::Invalid)?.remove(key);
    }
    Ok(value)
}

impl Authority {
    pub(super) fn new(path: &Path, config: &Config, identity: &Identity) -> crate::Result<Self> {
        match config.access {
            crate::config::Access::LocalTrusted { .. } => Ok(Self::Local(
                crate::capture_management::authority::Authority::new(path, config, identity)
                    .map_err(|_| crate::Error::Config("local settings authority"))?,
            )),
            crate::config::Access::Authenticated { .. } => Ok(Self::Operator {
                path: policy::outside_checkout(path)?,
                policy: policy::PolicyFile::new(config.operator_policy.clone())?,
                identity: identity.clone(),
                infrastructure: infrastructure(config)
                    .map_err(|_| crate::Error::Config("operator settings authority"))?,
            }),
        }
    }

    pub(super) fn authorize(&self, caller: &Caller) -> Result<(PrincipalId, Config), Error> {
        match (self, caller) {
            (Self::Local(authority), Caller::Local(actor)) => authority
                .configuration(*actor)
                .map(|config| (*actor, config))
                .map_err(|error| match error {
                    jj_store_service::capture_management::Error::Denied => Error::Denied,
                    _ => Error::Unavailable,
                }),
            (
                Self::Operator {
                    path,
                    policy,
                    identity,
                    infrastructure: expected,
                },
                Caller::Operator(token),
            ) => {
                let actor = policy
                    .read()
                    .map_err(|_| Error::Denied)?
                    .authorize(
                        token,
                        Permission::ManageConfiguration,
                        SystemClock.unix_seconds().map_err(|_| Error::Denied)?,
                    )
                    .map_err(|_| Error::Denied)?
                    .id();
                let config = Config::load(path).map_err(|_| Error::Unavailable)?;
                let installation = match &config.access {
                    crate::config::Access::Authenticated { installation, .. } => installation,
                    _ => return Err(Error::Denied),
                };
                if &infrastructure(&config)? != expected
                    || Identity::load(installation).map_err(|_| Error::Denied)? != *identity
                {
                    return Err(Error::Unavailable);
                }
                Ok((actor, config))
            }
            _ => Err(Error::Denied),
        }
    }
}
