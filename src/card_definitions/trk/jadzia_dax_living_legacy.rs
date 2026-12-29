// Oracle and official Star Trek release notes; no pinned XMage class exists.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::AddManaScaled {
                color: ChoiceColor::Green,
                amount: AmountValue::SourceTotalCounters,
            },
        ],
    )],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        )
    }],
    ..CardRules::EMPTY
};
