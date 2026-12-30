pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::grow(Subject::Source, 2, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::FIRST_STRIKE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
