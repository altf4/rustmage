pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OtherControlledCreatureTurnedFaceUp,
        &[Instruction::put_counters(
            Subject::Event,
            CounterKind::PlusOne,
            2,
        )],
    )],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Green, ChoiceColor::Green]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
