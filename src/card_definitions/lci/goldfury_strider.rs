pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(2),
                    filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 2, 0)],
        )
    }],
    ..CardRules::EMPTY
};
