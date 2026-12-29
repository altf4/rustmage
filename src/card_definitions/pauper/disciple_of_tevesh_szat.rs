pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -1, -1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black; 2]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -6, -6)],
        ),
    ],
    ..CardRules::EMPTY
};
