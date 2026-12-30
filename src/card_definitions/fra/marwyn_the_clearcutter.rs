pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: LAND_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::mana_and_tap(generic(2))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
