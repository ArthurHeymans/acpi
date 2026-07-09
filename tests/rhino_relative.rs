use acpi::aml::{
    namespace::AmlName,
    object::{Object, ReferenceKind},
};
use aml_test_tools::{RunTestResult, handlers::null_handler::NullHandler, new_interpreter, run_test_for_string};
use std::str::FromStr;

#[test]
fn rhino_relative_gpio_reference_package() {
    const AML: &str = r#"
DefinitionBlock("", "DSDT", 2, "COREBT", "RHINO", 1) {
    Scope (\_SB) {
        Device (LEDS) {
            Name (_HID, "PRP0001")
            Name (_DSD, Package () {
                ToUUID("daffd814-6eba-4d8c-8a91-bc9bbf4aa301"),
                Package () {
                    Package () {"gpios", Package () {^LEDS, 0, 0, 1}},
                }
            })
        }
    }
}
"#;

    let result = run_test_for_string(AML, new_interpreter(NullHandler {}), &None);
    let RunTestResult::Pass(interpreter) = result else {
        panic!("AML test failed");
    };

    let dsd = interpreter.evaluate(AmlName::from_str("\\_SB.LEDS._DSD").unwrap(), vec![]).unwrap();
    let Object::Package(top_level) = &*dsd else {
        panic!("_DSD is not a package");
    };
    let Object::Package(properties) = &*top_level[1] else {
        panic!("_DSD properties are not a package");
    };
    let Object::Package(gpio_property) = &*properties[0] else {
        panic!("GPIO property is not a package");
    };
    let Object::Package(gpio_ref) = &*gpio_property[1] else {
        panic!("GPIO reference is not a package");
    };

    assert!(matches!(&*gpio_ref[0], Object::Reference { kind: ReferenceKind::RefOf, .. }));
}
