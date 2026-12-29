// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
                },
                one(TargetRule::PLAYER),
                &[Instruction::discard_from(
                    PlayerSet::Targeted,
                    AmountValue::Fixed(1),
                )],
            )
        },
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
            },
            one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(1)],
        ),
    ],
    ..CardRules::EMPTY
};
