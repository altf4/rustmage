pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::PreventDamageToTargetsThisTurn,
            Instruction::IfAmountAtLeast {
                value: AmountValue::TargetPermanentStat {
                    group: 0,
                    value: StatValue::SourceRenowned,
                },
                minimum: 1,
                skip: 1,
            },
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
