pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -1, -1)],
    )],
    ..CardRules::EMPTY
};
