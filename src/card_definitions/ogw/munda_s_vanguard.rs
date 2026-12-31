pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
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
        &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
