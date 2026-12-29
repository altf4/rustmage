const OPPOSING_CREATURE_OR_PLANESWALKER: TargetRule =
    TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(OPPOSING_CREATURE_OR_PLANESWALKER),
        program: &[Instruction::damage(5)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledLegendaryCreature,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
