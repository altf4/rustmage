// Pinned Oracle and official Star Trek rules evidence; XMage has no set-table class.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::INDESTRUCTIBLE,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[Instruction::Assimilate(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
