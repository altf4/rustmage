pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(
            PlayerSet::EventObjectController,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
