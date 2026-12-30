pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_group(BattlefieldGroup::OPPOSING_CREATURES, AmountValue::Fixed(1)),
            Instruction::ProhibitBlocksThisTurn(PlayerSet::Opponent),
        ],
    ),

    ..CardRules::EMPTY
};
