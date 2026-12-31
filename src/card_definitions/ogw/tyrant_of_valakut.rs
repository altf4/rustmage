pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Surge {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Red, ChoiceColor::Red]),
            x_symbols: 0,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfSurged,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(3)],
    }],
    ..CardRules::EMPTY
};
