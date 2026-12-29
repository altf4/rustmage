// X counters precede one optional signed source-power sample for the other-creature group.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Green, ChoiceColor::Green],
            )),
            &[
                Instruction::ActivationX,
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::may(1),
                Instruction::SetPermanentGroupBaseStats {
                    filters: &[BattlefieldFilter::YOUR_CREATURE],
                    exclude_source: true,
                    power: Some(ResolvedStatValue::SourcePower),
                    toughness: Some(ResolvedStatValue::SourcePower),
                },
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
