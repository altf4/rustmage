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
                value: AmountValue::Stat(StatValue::CountUnion(&[
                    CountFilter {
                        subtype: Some("Wolf"),
                        ..CountFilter::controlled(0)
                    },
                    CountFilter {
                        subtype: Some("Werewolf"),
                        ..CountFilter::controlled(0)
                    },
                ])),
                minimum: 1,
                skip: 1,
            },
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
