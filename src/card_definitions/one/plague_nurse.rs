pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            &[Instruction::GrantToxicToOtherControlledToxicCreatures {
                amount: 1,
                duration: AnimationDuration::EndOfTurn,
            }],
        )
    }],
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
