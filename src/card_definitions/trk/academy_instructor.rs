// Pinned Oracle and XMage: live Officer-token power and noncreature cast trigger.
const OFFICER_BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Tokens(CountFilter {
        subtype: Some("Officer"),
        ..CountFilter::controlled(CREATURE_KIND)
    }),
    1,
    0,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(6008), 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(OFFICER_BONUS)],
    }],
    ..CardRules::EMPTY
};
