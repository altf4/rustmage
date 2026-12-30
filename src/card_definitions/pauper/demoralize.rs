pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grant_group(BattlefieldGroup::CREATURES, Keywords::MENACE),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
                skip: 1,
            },
            Instruction::ProhibitBlocksThisTurn(PlayerSet::Each),
        ],
    ),
    ..CardRules::EMPTY
};
