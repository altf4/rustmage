pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::Blight, 1),
            Instruction::SacrificeDiscardOrLoseLife {
                player: PlayerSet::Opponent,
                repetitions: AmountValue::SourceCounterQuantity(CounterKind::Blight),
                life: 4,
                exclude_target: false,
            },
        ],
    )],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeForGenericReduction,
            filter: SacrificeFilter {
                nonland: true,
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
