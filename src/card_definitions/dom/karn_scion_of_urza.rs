pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::OpponentChoosesRevealedTopTwo(
                    CounterKind::Silver,
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-1),
                &[Instruction::ReturnOwnedCounteredExileToHand(
                    CounterKind::Silver,
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::create_tokens(Card(5345), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
