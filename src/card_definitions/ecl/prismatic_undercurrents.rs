// Direct typed behavior from the pinned Oracle and XMage sources.
const COLORS: AmountValue = AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0)));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchScaled {
            spec: SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 5),
            maximum: COLORS,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalLandPlays(1)],
    }],
    ..CardRules::EMPTY
};
