const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard {
        kinds: ENCHANTMENT_KIND,
        keywords: Keywords::TRAMPLE.union(Keywords::LIFELINK),
        ward: 0,
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<2>(
                CounterSubject::Related,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
            program: &[Instruction::return_targets(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            )],
        },
    ],
    ..CardRules::EMPTY
};
