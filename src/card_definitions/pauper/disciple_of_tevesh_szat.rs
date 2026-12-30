pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -1, -1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Black; 2]))
                .with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -6, -6)],
        ),
    ],
    ..CardRules::EMPTY
};
