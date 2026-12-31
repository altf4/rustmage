use super::*;

#[path = "../support/bfz_colorless_grant.rs"]
mod grant;

pub(super) fn exercise(audit: &mut Audit) {
    const DEALER: CardRules = opener(2, 3);
    const RECIPIENT: CardRules = opener(0, 5);
    let mut t = Deal::new(&["Divination", "Circuit Mender"])
        .other(&["Aegis Turtle"])
        .rules("Divination", &grant::GRANT)
        .rules("Circuit Mender", &DEALER)
        .rules("Aegis Turtle", &RECIPIENT)
        .start(audit);
    t.resolve("Divination");
    let dealer = t.id("Circuit Mender");
    let source = t.game().object_ref(dealer);
    t.pick(|action| {
        matches!(
            action,
            Action::AnnounceSelfGrantedAbility { source: object, .. } if *object == source
        )
    });
    assert_eq!(t.kind(), K::Targets);
    t.target_card("Aegis Turtle");
    t.finish_payment();
    t.pass();
    assert_eq!(t.game().object_view(t.id("Aegis Turtle")).damage, 2);
    assert!(t.game().object_view(dealer).tapped);
}
