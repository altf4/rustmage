pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(7, &[ChoiceColor::Blue]))
            .with_self_sacrifice(),
        &[Instruction::draw(3)],
    )],
    ..CardRules::EMPTY
};
