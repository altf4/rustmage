pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Fixed(1),
        }],
    )],
    ..CardRules::EMPTY
};
