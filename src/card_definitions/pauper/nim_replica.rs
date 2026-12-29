pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            .with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -1, -1)],
    )],
    ..CardRules::EMPTY
};
