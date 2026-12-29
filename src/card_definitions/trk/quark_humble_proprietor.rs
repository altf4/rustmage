// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledTreasureTokensCannotBeSacrificed],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5302), 1)],
    }],
    ..CardRules::EMPTY
};
