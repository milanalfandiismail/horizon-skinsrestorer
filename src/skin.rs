use mod_api::{GameProfile, ProfileProperty};

use crate::store::StoredSkin;

pub const TEXTURES: &str = "textures";
const MAX_PROPERTIES: usize = 16;

/// Builds a stored skin from a resolved profile's `textures` property.
pub fn stored_from_profile(profile: &GameProfile) -> Option<StoredSkin> {
    find_textures(&profile.properties).map(|(value, signature)| StoredSkin { value, signature })
}

/// Finds the `textures` property and returns its value and signature.
pub fn find_textures(props: &[ProfileProperty]) -> Option<(String, Option<String>)> {
    props
        .iter()
        .find(|p| p.name == TEXTURES)
        .map(|p| (p.value.clone(), p.signature.clone()))
}

/// Replaces the `textures` property in place, keeping other properties and order.
/// If absent, appends it unless the 16-property reply limit is already reached.
pub fn replace_textures(
    props: &mut Vec<ProfileProperty>,
    value: String,
    signature: Option<String>,
) {
    if let Some(pos) = props.iter().position(|p| p.name == TEXTURES) {
        props[pos].value = value;
        props[pos].signature = signature;
        let mut seen = false;
        props.retain(|p| {
            if p.name != TEXTURES {
                return true;
            }
            if seen {
                return false;
            }
            seen = true;
            true
        });
    } else if props.len() < MAX_PROPERTIES {
        props.push(ProfileProperty::new(TEXTURES.to_owned(), value, signature));
    }
}

/// Removes every `textures` property.
pub fn remove_textures(props: &mut Vec<ProfileProperty>) {
    props.retain(|p| p.name != TEXTURES);
}

/// Computes the properties sent with a login reply.
///
/// Records the game's own `textures` property in `original` (once) so `/skin own`
/// can restore it later, then overrides `textures` with the stored skin when one exists.
pub fn resolved_login_properties(
    props: &[ProfileProperty],
    stored: Option<&StoredSkin>,
    original: &mut Option<StoredSkin>,
) -> Vec<ProfileProperty> {
    if original.is_none() {
        if let Some((value, signature)) = find_textures(props) {
            *original = Some(StoredSkin { value, signature });
        }
    }
    let mut resolved = props.to_vec();
    if let Some(skin) = stored {
        replace_textures(&mut resolved, skin.value.clone(), skin.signature.clone());
    }
    resolved
}

/// Picks the skin that `/skin own` should apply: the original login textures first,
/// then the skin resolved for the player's own name.
pub fn original_skin(
    resolved: Option<&StoredSkin>,
    original: Option<&StoredSkin>,
) -> Option<StoredSkin> {
    original.or(resolved).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prop(name: &str, value: &str, signature: Option<&str>) -> ProfileProperty {
        ProfileProperty::new(
            name.to_owned(),
            value.to_owned(),
            signature.map(str::to_owned),
        )
    }

    fn skin(value: &str, signature: Option<&str>) -> StoredSkin {
        StoredSkin {
            value: value.to_owned(),
            signature: signature.map(str::to_owned),
        }
    }

    #[test]
    fn find_textures_returns_value_and_signature() {
        let props = vec![prop("a", "1", None), prop("textures", "v", Some("s"))];
        assert_eq!(
            find_textures(&props),
            Some(("v".to_owned(), Some("s".to_owned())))
        );
        assert_eq!(find_textures(&[prop("a", "1", None)]), None);
    }

    #[test]
    fn replace_textures_keeps_other_properties_and_order() {
        let mut props = vec![
            prop("a", "1", None),
            prop("textures", "old", Some("oldsig")),
            prop("b", "2", None),
        ];
        replace_textures(&mut props, "new".to_owned(), None);
        assert_eq!(
            props,
            vec![
                prop("a", "1", None),
                prop("textures", "new", None),
                prop("b", "2", None),
            ]
        );
    }

    #[test]
    fn replace_textures_appends_when_absent() {
        let mut props = vec![prop("a", "1", None)];
        replace_textures(&mut props, "new".to_owned(), Some("sig".to_owned()));
        assert_eq!(props.len(), 2);
        assert_eq!(props[1], prop("textures", "new", Some("sig")));
    }

    #[test]
    fn replace_textures_does_not_exceed_property_limit() {
        let mut props: Vec<_> = (0..16).map(|i| prop(&format!("p{i}"), "v", None)).collect();
        replace_textures(&mut props, "new".to_owned(), None);
        assert_eq!(props.len(), 16);
        assert!(find_textures(&props).is_none());
        props.pop();
        replace_textures(&mut props, "new".to_owned(), None);
        assert_eq!(props.len(), 16);
        assert_eq!(
            props.last(),
            Some(&prop("textures", "new", None))
        );
    }

    #[test]
    fn replace_textures_collapses_duplicates() {
        let mut props = vec![
            prop("textures", "one", None),
            prop("x", "1", None),
            prop("textures", "two", None),
        ];
        replace_textures(&mut props, "new".to_owned(), None);
        assert_eq!(
            props,
            vec![prop("textures", "new", None), prop("x", "1", None)]
        );
    }

    #[test]
    fn remove_textures_removes_all_occurrences() {
        let mut props = vec![
            prop("textures", "one", None),
            prop("x", "1", None),
            prop("textures", "two", None),
        ];
        remove_textures(&mut props);
        assert_eq!(props, vec![prop("x", "1", None)]);
    }

    #[test]
    fn stored_skin_overrides_login_textures() {
        let props = vec![
            prop("a", "1", None),
            prop("textures", "login", Some("loginsig")),
        ];
        let mut original = None;
        let resolved = resolved_login_properties(
            &props,
            Some(&skin("stored", Some("storedsig"))),
            &mut original,
        );
        assert_eq!(
            resolved,
            vec![
                prop("a", "1", None),
                prop("textures", "stored", Some("storedsig")),
            ]
        );
        assert_eq!(original, Some(skin("login", Some("loginsig"))));
    }

    #[test]
    fn without_stored_skin_original_properties_survive() {
        let props = vec![
            prop("a", "1", None),
            prop("textures", "login", Some("loginsig")),
        ];
        let mut original = None;
        let resolved = resolved_login_properties(&props, None, &mut original);
        assert_eq!(resolved, props);
        assert_eq!(original, Some(skin("login", Some("loginsig"))));
    }

    #[test]
    fn offline_login_without_textures_yields_empty() {
        let props: Vec<ProfileProperty> = vec![];
        let mut original = None;
        let resolved = resolved_login_properties(&props, None, &mut original);
        assert!(resolved.is_empty());
        assert_eq!(original, None);
    }

    #[test]
    fn original_is_recorded_only_once() {
        let props = vec![prop("textures", "login", None)];
        let mut original = Some(skin("first", Some("firstsig")));
        let resolved = resolved_login_properties(&props, None, &mut original);
        assert_eq!(resolved, props);
        assert_eq!(original, Some(skin("first", Some("firstsig"))));
    }

    #[test]
    fn original_skin_prefers_original_then_resolved() {
        let resolved = skin("resolved", None);
        let original = skin("original", Some("sig"));
        assert_eq!(
            original_skin(Some(&resolved), Some(&original)),
            Some(original.clone())
        );
        assert_eq!(original_skin(Some(&resolved), None), Some(resolved));
        assert_eq!(original_skin(None, Some(&original)), Some(original));
        assert_eq!(original_skin(None, None), None);
    }

    #[test]
    fn stored_skin_from_profile_requires_textures() {
        let profile = GameProfile::new(
            1,
            "Alex".into(),
            vec![prop("textures", "value", Some("sig"))],
        );
        assert_eq!(
            stored_from_profile(&profile),
            Some(skin("value", Some("sig")))
        );
        let bare = GameProfile::new(2, "Steve".into(), vec![prop("other", "x", None)]);
        assert_eq!(stored_from_profile(&bare), None);
    }
}
