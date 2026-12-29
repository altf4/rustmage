pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileDamagedIfDiesThisTurn,
            Instruction::damage_group(
                &[BattlefieldFilter::CREATURE_OR_PLANESWALKER],
                AmountValue::Fixed(1),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
