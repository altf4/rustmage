use super::*;

const DASH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceDashed),
        )],
    }],
    extras: &CardExtras {
        dash_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Bear Cub", "Grizzly Bears"])
        .rules("Bear Cub", &DASH)
        .rules("Grizzly Bears", &DASH)
        .start(audit);
    let mut entrants = Vec::new();
    for name in ["Bear Cub", "Grizzly Bears"] {
        let id = trial.id(name);
        trial.act(Action::AnnounceDash {
            object: trial.game().object_ref(id),
            face: CastFace::Normal,
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        });
        assert_eq!(trial.kind(), K::PayCosts);
        trial.pay();
        trial.pass();
        assert!(trial.game().keywords(id).contains(Keywords::HASTE));
        entrants.push(trial.game().object_ref(id));
    }

    trial.until(K::OrderTriggers);
    trial.first(K::OrderTriggers);
    assert_eq!(trial.game().state.stack.len(), 2);
    assert!(
        trial
            .game()
            .state
            .stack
            .iter()
            .all(|item| item.kind == StackKind::DelayedReturn)
    );
    trial.pass();
    trial.pass();
    for entrant in entrants {
        assert_ne!(trial.game().object_ref(entrant.card), entrant);
        assert_eq!(trial.game().object_view(entrant.card).zone, Zone::Hand);
    }
}
