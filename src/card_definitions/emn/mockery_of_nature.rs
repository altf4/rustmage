pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Emerge(ManaCost::with_symbols(
            7,
            &[ChoiceColor::Green],
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::may(1), Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
