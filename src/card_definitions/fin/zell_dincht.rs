// Direct typed behavior from the pinned Oracle and XMage sources.
const LAND_POWER: ScalingModifier = ScalingModifier::source(StatValue::CONTROLLER_LANDS, 1, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdditionalLandPlays(1)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(LAND_POWER)],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::return_controlled(SacrificeFilter::LAND, None)],
    }],
    ..CardRules::EMPTY
};
