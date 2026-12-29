// Declaration history is checked at trigger and resolution; the Vehicle need not remain attacking.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
        CreatureFilter {
            subtype: Some("Vehicle"),
            ..CreatureFilter::YOURS
        },
        Keywords::HASTE,
    ))],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::YouAttack,
            guard: StepGuard::DeclaredAttackSubtypesAll(&["Pirate", "Vehicle"]),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(3), Instruction::discard(2)],
    }],
    ..CardRules::EMPTY
};
