pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::LAND),
        program: &[Instruction::GrantLandManaChoiceUntilSourceCast { colors: 19 }],
    }],

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
    }],
    ..CardRules::EMPTY
};
