// Source-audited direct typed definition; see paired provenance.
const GRANT: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        attacking: true,
        tokens: Some(true),
        ..CreatureFilter::YOURS
    },
    Keywords::FLYING,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
