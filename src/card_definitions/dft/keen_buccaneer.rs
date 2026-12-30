pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
            &[
                Instruction::draw(1),
                Instruction::discard(1),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        )
    }],
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
