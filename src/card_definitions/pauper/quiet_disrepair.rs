pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(16 | 32))),
    aura: Some(AuraSpec {
        kinds: 48,
        relation: -1,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy enchanted permanent.",
                targets: TargetPlan::NONE,
                program: &[Instruction::DestroyAttached],
            },
            SpellMode {
                text: "You gain 2 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(2)],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
