pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])).with_self_sacrifice(),
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
