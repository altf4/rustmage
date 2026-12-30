pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellsTargetingSourceReduction(1)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::ReturnDepartedSourceTransformedAttachedToTargetPlayer],
    }],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
