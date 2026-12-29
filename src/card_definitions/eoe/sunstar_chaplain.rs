pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_TAPPED_CREATURES, 2),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveCreatureCounter(CounterKind::PlusOne),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ARTIFACT_OR_CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
