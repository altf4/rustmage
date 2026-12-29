// Source-audited direct typed definition; see paired provenance.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter {
            subtype: Some("Dragon"),
            ..CreatureFilter::OTHER_YOURS
        }],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::copy_spell(
            SpellCopyCount::EarlierSpellsThisTurn,
        )],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
