pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            // Creature status is live. Only a noncreature needs both color receipts.
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter::ANY,
                skip: 1,
            },
            Instruction::Skip(2),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Green),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::White),
                minimum: 1,
                skip: 1,
            },
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};
