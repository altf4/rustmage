pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
            one(TargetRule::CREATURE),
            &[Instruction::PreventNextControllerUntap(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
            &[Instruction::surveil(2)],
        ),
    ],
    ..CardRules::EMPTY
};
