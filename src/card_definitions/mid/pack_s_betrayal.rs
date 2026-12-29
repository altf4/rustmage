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
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Wolf"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    },
                    CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Werewolf"),
                        basic: false,
                        other: false,
                        cards_only: false,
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
