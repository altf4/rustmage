pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            one(TargetRule::PLAYER),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 1, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
