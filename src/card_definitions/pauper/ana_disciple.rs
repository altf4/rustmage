pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -2, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
