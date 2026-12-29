pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::TreasureManaSpent,
                minimum: 1,
                skip: 1,
            },
            Instruction::grow(Subject::Targets, 2, 0),
        ],
    ),

    ..CardRules::EMPTY
};
