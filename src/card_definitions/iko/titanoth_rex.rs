pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(11, 11),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
            discard: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Trample,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
