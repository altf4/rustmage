const HAND_PENALTY: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::OpponentHandSize,
    stats: Stats {
        power: -1,
        toughness: -1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(HAND_PENALTY)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
