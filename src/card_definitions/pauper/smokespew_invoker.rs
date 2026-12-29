pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Black])),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -3, -3)],
    )],
    ..CardRules::EMPTY
};
