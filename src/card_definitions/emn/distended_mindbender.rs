pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Emerge(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Black, ChoiceColor::Black],
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::RevealTargetHandDiscardManaValuePartition(3)],
    }],
    ..CardRules::EMPTY
};
