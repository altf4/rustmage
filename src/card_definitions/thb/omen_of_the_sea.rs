pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::scry(2),
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])).with_self_sacrifice(),
        &[Instruction::scry(2)],
    )],
    ..CardRules::EMPTY
};
