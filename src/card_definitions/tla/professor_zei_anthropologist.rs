pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::TAP
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::OwnTurn,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(generic(1))
                },
                one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
                &[Instruction::RETURN_TO_HAND],
            )
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
