pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[
                    Keywords::protection_from_color(ChoiceColor::White),
                    Keywords::protection_from_color(ChoiceColor::Blue),
                    Keywords::protection_from_color(ChoiceColor::Black),
                    Keywords::protection_from_color(ChoiceColor::Red),
                    Keywords::protection_from_color(ChoiceColor::Green),
                ],
            },
        ],
    ),
    ..CardRules::EMPTY
};
