pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        &[Instruction::AttackWithoutDefenderThisTurn],
    )],
    ..CardRules::EMPTY
};
