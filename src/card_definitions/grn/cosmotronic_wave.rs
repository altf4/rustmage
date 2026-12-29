pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_group(
                &[BattlefieldFilter::OPPOSING_CREATURE],
                AmountValue::Fixed(1),
            ),
            Instruction::ProhibitBlocksThisTurn(PlayerSet::Opponent),
        ],
    ),

    ..CardRules::EMPTY
};
