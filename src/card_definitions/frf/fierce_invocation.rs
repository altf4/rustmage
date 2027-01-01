pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureEntryResult,
            Instruction::ManifestLibraryTop,
            Instruction::PutEntryResultCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(2),
            },
        ],
    ),
    ..CardRules::EMPTY
};
