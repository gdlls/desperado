//! Permission checks: the provider slot's answer, else the default a plugin registered, else
//! operators.

use std::sync::PoisonError;

use soulshale_abi::{self as abi, status};

use crate::Inner;

/// The permission provider's answer, or the default (operators have every node).
pub(crate) fn has_permission(inner: &Inner, player: u128, node: &str, operator: bool) -> bool {
    provider_answer(inner, player, node)
        .unwrap_or_else(|| default_permission(inner, node, operator))
}

/// The provider's explicit answer, else a registered default; `None` when nobody decides.
pub(crate) fn permission_answer(
    inner: &Inner,
    player: u128,
    node: &str,
    operator: bool,
) -> Option<bool> {
    provider_answer(inner, player, node).or_else(|| registered_default(inner, node, operator))
}

/// What the permission provider answers, if it decides the node. A `soulshale.command.<sub>`
/// node it does not decide falls back to the node of the old name, `vanillite.command.<sub>`
/// (#480), so existing permission setups keep working.
pub(crate) fn provider_answer(inner: &Inner, player: u128, node: &str) -> Option<bool> {
    provider_answer_exact(inner, player, node).or_else(|| {
        let sub = node.strip_prefix("soulshale.command.")?;
        provider_answer_exact(inner, player, &format!("vanillite.command.{sub}"))
    })
}

/// What the permission provider answers for exactly `node`.
pub(crate) fn provider_answer_exact(inner: &Inner, player: u128, node: &str) -> Option<bool> {
    // Copied out: no lock is held while the provider runs (another thread may wait for it).
    let (plugin, check, user) = {
        let provider = inner
            .permission
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        let provider = provider.as_ref()?;
        (
            inner.plugin(provider.plugin)?,
            provider.check,
            provider.user,
        )
    };
    let mut answer = abi::permission::UNDEFINED;
    // A pure query: it may nest into a call of the provider running on this thread (a command
    // its task dispatches for a player). A refused or failed check denies.
    let s = plugin.call_query("permission check", || {
        // SAFETY: the provider's function and user data are valid for the life of its library.
        unsafe {
            check(
                user.0,
                abi::Uuid::from_u128(player),
                abi::Str::new(node),
                &mut answer,
            )
        }
    });
    match (s, answer) {
        (status::OK, abi::permission::ALLOW) => Some(true),
        (status::OK, abi::permission::UNDEFINED) => None,
        _ => Some(false),
    }
}

/// Who has a node without a provider's answer: its registered default, else operators.
/// Bukkit's command permissions with the default `TRUE` (`CommandPermissions`): everyone has
/// them unless a plugin registers the node otherwise or the permission provider decides.
pub(crate) const DEFAULT_TRUE: [&str; 2] = ["bukkit.command.plugins", "bukkit.command.version"];

pub(crate) fn default_permission(inner: &Inner, node: &str, operator: bool) -> bool {
    registered_default(inner, node, operator)
        .unwrap_or_else(|| DEFAULT_TRUE.contains(&node) || operator)
}

/// The default a plugin registered for a node.
pub(crate) fn registered_default(inner: &Inner, node: &str, operator: bool) -> Option<bool> {
    let defaults = inner
        .permission_defaults
        .read()
        .unwrap_or_else(PoisonError::into_inner);
    match defaults.get(node).copied()? {
        abi::permission_default::TRUE => Some(true),
        abi::permission_default::FALSE => Some(false),
        abi::permission_default::NOT_OP => Some(!operator),
        _ => Some(operator),
    }
}
