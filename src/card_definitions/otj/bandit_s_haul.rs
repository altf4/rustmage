pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::CommittedCrime),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loot,
            1,
        )],
    }],
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                remove: Some((Some(CounterKind::Loot), 2)),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
