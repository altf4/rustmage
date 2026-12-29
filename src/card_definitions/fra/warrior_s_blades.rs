// Direct Oracle behavior; admission awaits target-dependent cost tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(3), Instruction::gain_life(3)],
    }],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 1)],
    }],
    extras: &CardExtras {
        activation_target_counter_discounts: &[(0, CounterKind::PlusOne)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
