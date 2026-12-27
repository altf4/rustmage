pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            min_mana: 0,
            max_mana: u32::MAX,
            tapped: false,
        }),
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
