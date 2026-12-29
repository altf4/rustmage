pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
