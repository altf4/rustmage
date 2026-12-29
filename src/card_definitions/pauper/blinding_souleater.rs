pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::White),
            Instruction::Tap(Subject::Targets),
        ],
    )],
    ..CardRules::EMPTY
};
