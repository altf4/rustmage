// Whole Oracle: additive other-artifact power and frozen entry intervening-if.
const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter {
        other: true,
        ..CountFilter::controlled(ARTIFACT_KIND)
    }),
    1,
    0,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::ArtifactEnteredThisTurn,
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
