pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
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
            Instruction::Scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
