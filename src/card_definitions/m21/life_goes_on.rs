pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CreaturesDiedThisTurn),
                minimum: 1,
                skip: 2,
            },
            Instruction::gain_life(8),
            Instruction::Skip(1),
            Instruction::gain_life(4),
        ],
    ),
    ..CardRules::EMPTY
};
