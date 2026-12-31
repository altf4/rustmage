pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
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
        one(TargetRule::OPPONENT),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};
