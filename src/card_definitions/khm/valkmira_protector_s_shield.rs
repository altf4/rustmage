const PREVENT: ReplacementSpec = ReplacementSpec::PreventOpposingDamageToControllerOrPermanent(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTargetsControllerOrOtherPermanent,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(
            CounterSubject::RelatedAbilityController,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
