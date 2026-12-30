pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White])),
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
