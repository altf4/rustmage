const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::GRAVEYARD_CARDS,
    minimum: 7,
};
const BOOST: ScalingModifier = ScalingModifier::source(THRESHOLD, 2, 2);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalDeathTrigger {
                condition: THRESHOLD,
                ability: 0,
            },
            StaticAbilityFragment::ScalingModifier(BOOST),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::lose_life(4)],
    }],
    ..CardRules::EMPTY
};
