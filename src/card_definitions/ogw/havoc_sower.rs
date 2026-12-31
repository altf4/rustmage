pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        &[Instruction::grow(Subject::Source, 2, 1)],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
