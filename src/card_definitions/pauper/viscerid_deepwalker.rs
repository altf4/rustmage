pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Blue]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
