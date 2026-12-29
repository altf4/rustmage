const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::ControlledInstantSorceryKeywords(
        Keywords::LIFELINK,
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileRandomMatchingGraveyardRemember {
                filter: CastFilter::InstantSorcery,
                amount: 1,
            },
            Instruction::GrantRememberedExileCastThenExile,
        ],
    }],
    ..CardRules::EMPTY
};
