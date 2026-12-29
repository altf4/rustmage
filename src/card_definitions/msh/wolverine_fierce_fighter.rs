// Full frozen Oracle and pinned Java; healing preserves simultaneous damage and history.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(
        0,
        ReplacementSpec::HealPreviousDamageToSelf,
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::HASTE,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[Instruction::FightSource],
    }],
    ..CardRules::EMPTY
};
