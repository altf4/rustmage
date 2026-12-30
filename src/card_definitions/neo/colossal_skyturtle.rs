pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
                },
                one(TargetRule::in_your_graveyard(0)),
                &[Instruction::RETURN_TO_HAND],
            )
        },
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
                },
                one(TargetRule::CREATURE),
                &[Instruction::RETURN_TO_HAND],
            )
        },
    ],
    triggers: &[TriggeredAbility::ward::<2>()],
    ..CardRules::EMPTY
};
