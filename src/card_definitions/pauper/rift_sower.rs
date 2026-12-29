pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 2,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Green]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
