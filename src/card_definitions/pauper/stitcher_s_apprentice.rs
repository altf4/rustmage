pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[
            Instruction::create_tokens(Card::from_catalogue_id(16008), 1),
            Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::CREATURE, 1),
        ],
    )],
    ..CardRules::EMPTY
};
