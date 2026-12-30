pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                keywords: Keywords::DEFENDER,
                ..SacrificeFilter::CREATURE
            })),
            ..ActivationCost::mana_and_tap(generic(2))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
