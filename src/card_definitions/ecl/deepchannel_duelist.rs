// Direct typed behavior; full Oracle and pinned XMage dependencies reviewed.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter {
            subtype: Some("Merfolk"),
            ..CreatureFilter::OTHER_YOURS
        }],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Merfolk"),
        }),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
