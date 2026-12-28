use super::*;

const PRICE_SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        opening_hand_battlefield: true,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterLimitedZeroCast(
            CounterKind::Time,
        )],
    }],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Mind Stone", "Ornithopter", "Mox Amber"])
        .rules("Mind Stone", &PRICE_SOURCE)
        .start(audit);
    let provider = trial.game().object_ref(trial.id("Mind Stone"));
    let thopter = trial.id("Ornithopter");
    let route = |reference| Action::AnnounceCounterLimitedZeroCast {
        object: reference,
        provider,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    trial.act(route(trial.game().object_ref(thopter)));
    assert_eq!(trial.kind(), K::PayCosts);
    assert!(
        trial
            .game()
            .observe(P0)
            .used_free_hand_permissions
            .is_empty()
    );
    trial.pay();
    trial.pass();
    assert!(trial.game().on_battlefield(thopter));
    assert_eq!(
        trial.game().observe(P0).used_free_hand_permissions,
        [provider]
    );
    let another = trial.game().object_ref(trial.id("Mox Amber"));
    trial.reject(route(another));
    trial.main_phase(3);
    trial.act(route(another));
    trial.pay();
    trial.pass();
    assert!(trial.game().on_battlefield(another.card));
}
