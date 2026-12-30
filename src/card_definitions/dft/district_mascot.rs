// Full Oracle and pinned source bodies reviewed; explicit paid activation and saddle/exhaust lifecycle.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::PlusOne), 2)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            one(TargetRule::ARTIFACT),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::saddle::<1>(),
    ],
    enters: Counters {
        plus_one: 1,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    ..CardRules::EMPTY
};
