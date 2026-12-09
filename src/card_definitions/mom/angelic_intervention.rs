pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[
                    Keywords::PROTECTION_WHITE,
                    Keywords::PROTECTION_BLUE,
                    Keywords::PROTECTION_BLACK,
                    Keywords::PROTECTION_RED,
                    Keywords::PROTECTION_GREEN,
                    Keywords::PROTECTION_COLORLESS,
                ],
            },
            Instruction::PutCountersOnTargetKinds {
                kinds: 1,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
