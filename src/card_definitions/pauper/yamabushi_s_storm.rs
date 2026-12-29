pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(1)),
            Instruction::ExileDamagedCreatureIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
