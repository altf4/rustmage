pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Wall"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::mana(ManaCost::GREEN)
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
