pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])).with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
