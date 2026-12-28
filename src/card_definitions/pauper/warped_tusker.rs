pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 8),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfCast,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(13274), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfCycled,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(13274), 1)],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 1, 0],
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
