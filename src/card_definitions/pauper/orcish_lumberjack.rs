pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Forest"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::Combination {
            mask: colors::RED | colors::GREEN,
            amount: 3,
        })],
    )],
    ..CardRules::EMPTY
};
