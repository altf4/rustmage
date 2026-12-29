pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Discard,
                    any: &[CostMatch::Historic],
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    ..CardRules::EMPTY
};
