pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(1 | PLANESWALKER_KIND)),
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
