pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSpellDealsDamage,
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Flame,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: false,
            remove: Some((Some(CounterKind::Flame), 1)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::exile_and_play_this_turn(1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};
