// Complete pinned Oracle and XMage behavior, with actual card-specific outcome proof.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Green])),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                3,
            )],
        )
    }],
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
