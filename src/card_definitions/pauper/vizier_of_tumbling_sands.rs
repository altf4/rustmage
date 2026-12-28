pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(object(0)),
        program: &[Instruction::Untap],
    }],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            cycling: true,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                discard: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Untap],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
