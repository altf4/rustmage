// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Blue, ChoiceColor::Green],
        )),
        &[Instruction::gain_life(2), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
