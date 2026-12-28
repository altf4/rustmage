pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::LoseLifeScaled(
                PlayerSet::Targeted,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Zombie"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            ),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        cost: ActivationCost {
            generic: 0,
            colored: [0, 0, 2, 0, 0, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
