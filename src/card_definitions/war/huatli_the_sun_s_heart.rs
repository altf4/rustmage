pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        -3,
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::GreatestCreatureToughness,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCombatDamageByToughness],
    }],
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
