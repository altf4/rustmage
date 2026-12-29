pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
            },
            TargetPlan::up_to(2, TargetRule::OPPOSING_CREATURE),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventNextControllerUntap(Subject::Targets),
            ],
        )
    }],
    ..CardRules::EMPTY
};
