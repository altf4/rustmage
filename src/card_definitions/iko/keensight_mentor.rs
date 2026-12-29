pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::creature_you_control(),
            predicate: &TargetPredicate::WithoutSubtype("Human"),
        }),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Vigilance,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_group_counters(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                keyword: Keywords::VIGILANCE,
                ..CreatureFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
