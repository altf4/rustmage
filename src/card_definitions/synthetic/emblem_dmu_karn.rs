pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Emblem,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::ARTIFACT,
                }),
                ..ActivationCost::ZERO
            },
            one(TargetRule::Any),
            &[Instruction::damage(1)],
        )
    }],
    ..CardRules::EMPTY
};
