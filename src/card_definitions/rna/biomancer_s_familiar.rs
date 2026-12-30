pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[Instruction::GrantNextAdaptIgnoringCounters],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledActivationReduction {
            kinds: CREATURE_KIND,
            amount: ActivationReductionAmount::Fixed(2),
            leave_one_mana: true,
        }],
    }],
    ..CardRules::EMPTY
};
