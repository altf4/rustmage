pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Blue])).with_self_sacrifice(),
        &[Instruction::draw(3)],
    )],
    ..CardRules::EMPTY
};
