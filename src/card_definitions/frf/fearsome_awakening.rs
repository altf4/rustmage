pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::IfEntryResultSubtype {
                subtypes: &["Dragon"],
                skip: 1,
            },
            Instruction::PutEntryResultCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(2),
            },
        ],
    ),
    ..CardRules::EMPTY
};
