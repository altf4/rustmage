pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::put_counters(Subject::Source, CounterKind::Quest, 1),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            remove: Some((Some(CounterKind::Quest), 3)),
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::up_to(2, TargetRule::in_your_graveyard(1)),
        program: &[Instruction::ReturnToHand],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
