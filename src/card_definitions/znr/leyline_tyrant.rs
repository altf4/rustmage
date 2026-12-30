pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RetainManaColor(ChoiceColor::Red)],
    }],
    triggers: &[
        TriggeredAbility::dies(&[Instruction::MayPayColoredUnitsReflexive {
            ability: 1,
            color: ChoiceColor::Red,
        }]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::ChosenX)],
        },
    ],
    ..CardRules::EMPTY
};
