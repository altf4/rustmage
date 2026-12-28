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
            Instruction::MayPayCostsFor {
                players: PlayerSet::Targeted,
                costs: &[ResolutionCost {
                    mana: generic(2),
                    ..ResolutionCost::FREE
                }],
                skip: 2,
            },
            Instruction::Damage(2),
            Instruction::Skip(1),
            Instruction::Damage(4),
            Instruction::Skip(4),
            Instruction::MayPayCostsFor {
                players: PlayerSet::TargetController,
                costs: &[ResolutionCost {
                    mana: generic(2),
                    ..ResolutionCost::FREE
                }],
                skip: 2,
            },
            Instruction::Damage(2),
            Instruction::Skip(1),
            Instruction::Damage(4),
        ],
    ),
    ..CardRules::EMPTY
};
