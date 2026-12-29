pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])).with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
