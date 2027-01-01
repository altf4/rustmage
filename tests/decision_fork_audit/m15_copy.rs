use super::*;

#[path = "../m15_support/entry_copy.rs"]
mod entry_copy;

#[test]
fn added_copiable_activation_survives_reconstruction_and_returns_the_exact_copy() {
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Bear Cub", "Hill Giant"])
        .rules("Hill Giant", &entry_copy::COPY)
        .start(&mut audit);
    let original = t.id("Bear Cub");
    let copy = t.id("Hill Giant");
    t.resolve("Bear Cub");
    t.resolve("Hill Giant");
    t.act(Action::ChooseEntryCopy {
        object: Some(t.game().object_ref(original)),
    });
    let recipient = t.game().object_ref(copy);
    t.pick(|action| matches!(action,Action::AnnounceInheritedAbility {source, ..} if *source == recipient));
    t.finish_payment();
    t.pass();
    assert!(t.game().on_battlefield(original));
    assert_eq!(t.game().object_view(copy).zone, Zone::Hand);
}
