// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
const ARTIFACT_CREATURE_VIGILANCE: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        required_kinds: ARTIFACT_KIND,
        ..CreatureFilter::YOURS
    },
    Keywords::VIGILANCE,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(
        ARTIFACT_CREATURE_VIGILANCE,
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5437), 1)],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
