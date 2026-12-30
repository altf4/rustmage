pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(3)),
        &[Instruction::investigate(Card::from_catalogue_id(5296), 1)],
    )],
    ..CardRules::EMPTY
};
