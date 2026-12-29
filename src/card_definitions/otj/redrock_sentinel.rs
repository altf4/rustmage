pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[
            Instruction::draw(1),
            Instruction::create_tokens(Card(5302), 1),
        ],
    )],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
