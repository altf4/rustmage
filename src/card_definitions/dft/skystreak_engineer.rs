pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue])),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        )
    }],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
