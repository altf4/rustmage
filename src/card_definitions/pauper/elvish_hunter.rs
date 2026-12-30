pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        one(TargetRule::CREATURE),
        &[Instruction::PreventNextControllerUntap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
