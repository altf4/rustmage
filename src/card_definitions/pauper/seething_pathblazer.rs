pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Elemental"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        &[
            Instruction::grow(Subject::Source, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
