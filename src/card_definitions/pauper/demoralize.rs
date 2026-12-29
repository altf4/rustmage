pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grant_group(BattlefieldGroup::CREATURES, Keywords::MENACE),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::ProhibitBlocksThisTurn(PlayerSet::Each),
        ],
    ),
    ..CardRules::EMPTY
};
