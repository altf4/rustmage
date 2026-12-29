pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 2,
            cost: ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 1, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
