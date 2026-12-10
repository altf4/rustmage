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
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::Destroy],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
