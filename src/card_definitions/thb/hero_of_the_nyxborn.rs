pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5241), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::Any,
                    target: CastTarget::Source,
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(CreatureSet::YOURS, 1, 0)],
        },
    ],
    ..CardRules::EMPTY
};
