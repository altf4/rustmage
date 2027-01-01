pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White])),
        one(TargetRule::CREATURE),
        &[Instruction::PreventDamageToSourceFromTargetsThisTurn],
    )],
    ..CardRules::EMPTY
};
