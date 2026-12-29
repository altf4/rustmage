pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::may(1),
            Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Zombie"),
                    ..CountFilter::battlefield(CastRelation::Any, 0)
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
        program: &[Instruction::draw(1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
