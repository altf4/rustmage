pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red; 2])),
        one(TargetRule::PLAYER),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
