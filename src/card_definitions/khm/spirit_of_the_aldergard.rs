const OTHER_SNOW: ScalingModifier =
    ScalingModifier::source(StatValue::OtherControlledSnow(0), 1, 0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(OTHER_SNOW)],
    }],
    extras: &CardExtras {
        snow: true,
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
