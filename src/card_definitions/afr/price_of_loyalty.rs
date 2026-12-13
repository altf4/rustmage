pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::TreasureManaSpent,
                minimum: 1,
                skip: 1,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 0,
            },
        ],
    ),

    ..CardRules::EMPTY
};
