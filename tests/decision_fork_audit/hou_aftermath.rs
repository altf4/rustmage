use super::*;

#[path = "../hou_support/aftermath.rs"]
mod aftermath_fixture;

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Faithless Looting", "Thrash // Threat"])
        .rules("Threat", &aftermath_fixture::AFTERMATH_THREAT)
        .start(audit);
    let card = trial.id("Thrash // Threat");
    let choice = |half| Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    trial.reject(choice(SplitHalf::Right));
    trial.resolve("Faithless Looting");
    assert_eq!(trial.kind(), K::EffectDiscard);
    trial.act(Action::Discard { card });
    trial.pick(|action| matches!(action, Action::Discard { .. }));
    assert_eq!(trial.kind(), K::Priority);
    let grave = trial.game().object_ref(card);
    assert_eq!(trial.game().object_view(card).zone, Zone::Graveyard);
    trial.reject(choice(SplitHalf::Left));
    trial.act(choice(SplitHalf::Right));
    assert_eq!(trial.kind(), K::PayCosts);
    trial.pay();
    let stack = trial.game().object_ref(card);
    assert_ne!(stack, grave);
    assert!(trial.game().object_view(card).exile_on_exit);
    trial.pass();
    assert_eq!(trial.game().object_view(card).zone, Zone::Exile);
    assert_eq!(trial.game().object_view(card).name, "Thrash // Threat");
    assert!(!trial.game().object_view(card).exile_on_exit);
    assert_ne!(trial.game().object_ref(card), stack);
}
