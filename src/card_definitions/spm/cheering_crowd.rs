pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AtStep {
            step: TriggerStep::Main1,
            relation: CastRelation::Any,
        },
        &[
            Instruction::IfSourceCanReceiveCounters { skip: 3 },
            Instruction::may_for(PlayerSet::Active, 2),
            Instruction::PaySourceCounterPlacement {
                player: PlayerSet::Active,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::AddManaScaled {
                players: PlayerSet::Active,
                unit: ManaUnit::Colorless,
                amount: AmountValue::SourceTotalCounters,
                quality: &ManaQuality::ORDINARY,
            },
        ],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
