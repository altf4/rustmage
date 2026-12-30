pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 2,
            },
            Instruction::DiscardRandom(PlayerSet::Targeted, 2),
            Instruction::Skip(1),
            Instruction::DiscardRandom(PlayerSet::Targeted, 1),
        ],
    ),
    ..CardRules::EMPTY
};
