pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])).with_self_sacrifice(),
        one(TargetRule::ARTIFACT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
