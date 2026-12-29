pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
        },
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
