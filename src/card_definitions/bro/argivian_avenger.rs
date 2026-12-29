pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[
            Instruction::grow(Subject::Source, -1, -1),
            Instruction::ChooseGrantKeywords {
                subject: Subject::Source,
                choices: &[
                    Keywords::FLYING,
                    Keywords::VIGILANCE,
                    Keywords::DEATHTOUCH,
                    Keywords::HASTE,
                ],
            },
        ],
    )],
    ..CardRules::EMPTY
};
