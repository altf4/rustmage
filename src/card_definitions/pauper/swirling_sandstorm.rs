pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
                skip: 1,
            },
            Instruction::damage_group(
                BattlefieldGroup::CREATURES_WITHOUT_FLYING,
                AmountValue::Fixed(5),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
