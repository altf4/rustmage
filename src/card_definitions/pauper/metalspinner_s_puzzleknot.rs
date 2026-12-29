pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::lose_life(1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            .with_self_sacrifice(),
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    ..CardRules::EMPTY
};
