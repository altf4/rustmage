pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FIRST_STRIKE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter {
                    subtype: Some("Ally"),
                    other: true,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::TAP
        },
        one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
