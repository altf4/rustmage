pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::CaptureEntryResult,
            Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            },
            Instruction::IfEntryResultSubtype {
                subtypes: &["Spirit"],
                skip: 1,
            },
            Instruction::PutEntryResultCountersIfKinds {
                kinds: u16::MAX,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
