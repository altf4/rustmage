const DISTINCT: StatValue = StatValue::DistinctManaValues(CountFilter::in_your_graveyard(0));

const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &DISTINCT,
    minimum: 5,
};
const BOOST: ScalingModifier = ScalingModifier::source(THRESHOLD, 1, 1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Controller, 2)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::LIFELINK).when(THRESHOLD),
            ),
            StaticAbilityFragment::ScalingModifier(BOOST),
        ],
    }],
    ..CardRules::EMPTY
};
