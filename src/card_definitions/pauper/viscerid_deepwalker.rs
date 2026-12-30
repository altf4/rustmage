pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::BLUE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
