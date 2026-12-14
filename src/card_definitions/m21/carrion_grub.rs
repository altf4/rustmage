const GRAVE_POWER: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::GreatestCreatureCardPowerInGraveyard,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, GRAVE_POWER)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[GRAVE_POWER],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(
            PlayerSet::Controller,
            MillAmount::Fixed(4),
        )],
    }],
    ..CardRules::EMPTY
};
