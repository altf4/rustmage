pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealTargetHandExileNonlandRemember,
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 1,
            },
            Instruction::SearchTargetPlayerForRememberedExileName,
        ],
    ),
    ..CardRules::EMPTY
};
