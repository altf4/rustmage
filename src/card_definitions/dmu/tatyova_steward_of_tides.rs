pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: LAND_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::FLYING,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_LANDS, 7),
            event: &TriggerCondition::LANDFALL,
        },
        targets: TargetPlan::up_to(1, TargetRule::your_permanent(LAND_KIND)),
        program: &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                base: Some((3, 3)),
                keywords: Keywords::HASTE,
                duration: AnimationDuration::Permanent,
            },
        )],
    }],
    ..CardRules::EMPTY
};
