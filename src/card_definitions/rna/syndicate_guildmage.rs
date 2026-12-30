pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
            one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(2)],
        ),
    ],
    ..CardRules::EMPTY
};
