use std::str::FromStr;

use acpi::{
    Handle,
    aml::{
        AmlError,
        namespace::{AmlName, Namespace, NamespaceLevelKind},
        object::Object,
    },
};

#[test]
fn namespace_rejects_relative_paths_without_panicking() {
    let mut namespace = Namespace::new(Handle(0));
    let relative = AmlName::from_str("_STA").unwrap();

    assert!(matches!(
        namespace.add_level(relative.clone(), NamespaceLevelKind::Scope),
        Err(AmlError::InvalidNormalizedName(_))
    ));
    assert!(matches!(
        namespace.insert(relative.clone(), Object::Integer(0).wrap()),
        Err(AmlError::InvalidNormalizedName(_))
    ));
    assert!(matches!(namespace.get(relative), Err(AmlError::InvalidNormalizedName(_))));
}

#[test]
fn relative_name_resolution_rejects_relative_scope_without_panicking() {
    let relative_name = AmlName::from_str("_STA").unwrap();
    let relative_scope = AmlName::from_str("DEV0").unwrap();

    assert!(matches!(relative_name.resolve(&relative_scope), Err(AmlError::InvalidNormalizedName(_))));
}
