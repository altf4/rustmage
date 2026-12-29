pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::in_your_graveyard(1),
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Vehicle"),
            },
        ])),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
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
