pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(15990),
        2,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        &[Instruction::Regenerate(Subject::Source)],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
