pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[
                    Keywords::PROTECTION_WHITE,
                    Keywords::PROTECTION_BLUE,
                    Keywords::PROTECTION_BLACK,
                    Keywords::PROTECTION_RED,
                    Keywords::PROTECTION_GREEN,
                ],
            },
            Instruction::Scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
