pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            nonland: true,
            tapped: false,
            other: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            // Creature status is live. Only a noncreature needs both color receipts.
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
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
