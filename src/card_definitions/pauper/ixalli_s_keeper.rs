pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Green]))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 5, 5),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
