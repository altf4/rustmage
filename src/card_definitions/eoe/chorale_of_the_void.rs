pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AttachedAttacks,
            // In two-player combat, the defender is the enchanted creature's
            // controller's opponent even when a permanent is being attacked.
            targets: one(TargetRule::graveyard(
                CREATURE_KIND,
                TargetRelation::Opponent,
            )),
            program: &[Instruction::ReturnTargetTappedAttacking],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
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
