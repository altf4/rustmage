pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(3),
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::RemoveKeywords {
            subject: Subject::Source,
            keywords: Keywords::DEFENDER,
        }],
    )],
    ..CardRules::EMPTY
};
