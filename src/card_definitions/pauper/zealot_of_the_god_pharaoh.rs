pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
        one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
