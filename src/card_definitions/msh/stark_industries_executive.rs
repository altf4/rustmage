pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)),
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    ..CardRules::EMPTY
};
