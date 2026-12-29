pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    other: true,
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                1,
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::PreventNextTargetCombatDamageToPlayersForTokens(Card(6677))],
        },
    ],
    ..CardRules::EMPTY
};
