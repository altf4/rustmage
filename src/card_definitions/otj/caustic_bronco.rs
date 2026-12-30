pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::If {
            guard: StepGuard::SourceSaddled,
            skip: 2,
        },
        Instruction::RevealTopToHandLoseManaValue(PlayerSet::Opponent),
        Instruction::Skip(1),
        Instruction::RevealTopToHandLoseManaValue(PlayerSet::Controller),
    ])],
    activated: &[ActivatedAbility::saddle::<3>()],
    ..CardRules::EMPTY
};
