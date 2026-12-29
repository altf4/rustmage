// One static ability starts in layer four and continues through layers six/seven.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Type,
    fragments: &[
        StaticAbilityFragment::AttachedSubtype("Soldier"),
        StaticAbilityFragment::AttachedLegendary,
        StaticAbilityFragment::attachment_stats(2, 2),
        StaticAbilityFragment::AttachmentKeywords(
            Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
        ),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedAttacksOrBlocks,
        targets: TargetPlan::up_to(
            usize::MAX,
            TargetRule::Filtered {
                base: &TargetRule::your_permanent(ARTIFACT_KIND),
                predicate: &TargetPredicate::Subtype("Equipment"),
            },
        ),
        program: &[Instruction::AttachEquipmentToAttached { group: 0 }],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
