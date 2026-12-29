pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE),
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 3,
            cost: ManaCost::WHITE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
