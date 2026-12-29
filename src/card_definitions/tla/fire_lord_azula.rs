pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::AddCombatRed(AmountValue::Fixed(2))],
        },
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::at_least(StatValue::SourceAttacking, 1),
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Any,
                    ordinal: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::COPY_SPELL],
        },
    ],
    ..CardRules::EMPTY
};
