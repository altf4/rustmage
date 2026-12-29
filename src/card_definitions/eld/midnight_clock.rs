const TICK: &[Instruction] = &[Instruction::put_counters(
    Subject::Source,
    CounterKind::Hour,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 2,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: TICK,
            cycling: false,
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: TICK,
        },
        TriggeredAbility {
            condition: TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Hour,
                threshold: 12,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ShuffleHandAndGraveyardThenDraw(7),
                Instruction::ExileBattlefieldSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
