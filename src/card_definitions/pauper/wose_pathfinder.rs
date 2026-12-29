pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Green]))
            },
            one(TargetRule::OTHER_CREATURE),
            &[
                Instruction::grow(Subject::Targets, 3, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
