pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Any,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        targets: TargetPlan::up_to(3, TargetRule::your_permanent(LAND_KIND)),
        program: &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                creature_types: AnimationCreatureTypes::Additional(&["Warrior"]),
                base: Some((2, 2)),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
        )],
    }],
    ..CardRules::EMPTY
};
