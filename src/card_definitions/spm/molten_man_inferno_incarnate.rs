const MOUNTAIN_BOOST: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter {
        subtype: Some("Mountain"),
        ..CountFilter::controlled(LAND_KIND)
    }),
    1,
    1,
);

const MOUNTAIN_ABILITY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(MOUNTAIN_BOOST)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::BasicLand,
                    SearchFilter::Subtype("Mountain"),
                ]),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: true,
            })],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Controller,
                SacrificeFilter::LAND,
                1,
            )],
        },
    ],
    static_groups: MOUNTAIN_ABILITY,
    ..CardRules::EMPTY
};
