pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AttachedAttacks,
            // In two-player combat, the defender is the enchanted creature's
            // controller's opponent even when a permanent is being attacked.
            targets: one(TargetRule::graveyard(1, TargetRelation::Opponent)),
            program: &[Instruction::ReturnTargetTappedAttacking],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::If {
                    guard: StepGuard::VoidActive,
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::SacrificeSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
