pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::TargetPlayerStat {
                    group: 0,
                    value: StatValue::Fixed(1),
                },
                minimum: 1,
                skip: 5,
            },
            Instruction::MayPayCosts {
                payer: PlayerSet::Targeted,
                costs: &[ResolutionCost::mana(generic(2))],
                skip: 2,
            },
            Instruction::damage(2),
            Instruction::Skip(1),
            Instruction::damage(4),
            Instruction::Skip(4),
            Instruction::MayPayCosts {
                payer: PlayerSet::TargetController,
                costs: &[ResolutionCost::mana(generic(2))],
                skip: 2,
            },
            Instruction::damage(2),
            Instruction::Skip(1),
            Instruction::damage(4),
        ],
    ),
    ..CardRules::EMPTY
};
