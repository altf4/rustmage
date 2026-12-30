// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility::tap(&[
        Instruction::mill(PlayerSet::Controller, 2),
        Instruction::If {
            guard: StepGuard::ColorlessCreatureCardInYourGraveyard,
            skip: 1,
        },
        Instruction::TransformSource,
    ])],
    ..CardRules::EMPTY
};
