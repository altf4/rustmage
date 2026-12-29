pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::TapAttached],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 1,
            colored: [0, 1, 0, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
