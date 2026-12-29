// Full pinned Oracle/XMage: draw the actual optional discard count, then place a counter.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            &[
                Instruction::discard_up_to_draw(2),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
