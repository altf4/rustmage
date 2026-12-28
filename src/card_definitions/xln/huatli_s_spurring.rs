pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: PLANESWALKER_KIND,
                    exclude: 0,
                    subtype: Some("Huatli"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 4,
                toughness: 0,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
