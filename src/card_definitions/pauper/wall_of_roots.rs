pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                1,
            ))],
        )
    }],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::ZeroMinusOne, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
