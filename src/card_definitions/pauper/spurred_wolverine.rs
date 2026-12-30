pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(2),
                filter: SacrificeFilter {
                    subtype: Some("Beast"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FIRST_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};
