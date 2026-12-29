pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
            .with_self_sacrifice(),
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
