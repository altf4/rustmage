pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::draw(1),
            Instruction::create_tokens(Card::from_catalogue_id(5246), 1),
        ],
    )],
    ..CardRules::EMPTY
};
