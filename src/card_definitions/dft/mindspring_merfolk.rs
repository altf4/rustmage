// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]))
            },
            &[
                Instruction::ActivationX,
                Instruction::Draw(PlayerSet::Controller, AmountValue::ChosenX),
                Instruction::put_group_counters(
                    BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Merfolk")]),
                    CounterKind::PlusOne,
                    1,
                ),
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
