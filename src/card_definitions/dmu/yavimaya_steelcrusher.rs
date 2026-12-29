pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnlistBonus,
        targets: TargetPlan::NONE,
        program: &[Instruction::ResolveEnlistBonus],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            sacrifice: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::ARTIFACT),
        program: &[Instruction::DESTROY],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
