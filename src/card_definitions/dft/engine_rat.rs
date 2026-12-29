// Complete printed behavior reviewed against full pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black])),
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(2),
        )],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
