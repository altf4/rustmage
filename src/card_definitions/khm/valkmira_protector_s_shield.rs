const PREVENT: ReplacementSpec = ReplacementSpec::PreventOpposingDamageToControllerOrPermanent(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTargetsControllerOrOtherPermanent,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: generic(1),
            subject: CounterSubject::RelatedAbilityController,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
