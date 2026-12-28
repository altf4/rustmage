const OTHER_SNOW: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::OtherControlledSnow(0),
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, OTHER_SNOW)],
    }],
    extras: &CardExtras {
        snow: true,
        scaling_modifiers: &[OTHER_SNOW],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[SearchFilter::Snow, SearchFilter::Land]),
            1,
        ))],
    }],
    ..CardRules::EMPTY
};
