pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Vehicle"),
            },
        ])),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlsEachPermanentType(16 | 32)),
                minimum: 1,
                skip: 1,
            },
            Instruction::PutEntryResultCountersIfKinds {
                kinds: u16::MAX,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
