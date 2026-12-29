pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileDamagedIfDiesThisTurn,
            Instruction::damage_group(
                BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
                AmountValue::Fixed(1),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
