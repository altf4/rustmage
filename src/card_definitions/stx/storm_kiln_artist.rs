const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
    1,
    0,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
