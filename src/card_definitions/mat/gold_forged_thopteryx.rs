pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentWard {
            filter: ControlledPermanentFilter {
                legendary: true,
                ..ControlledPermanentFilter::ANY
            },
            other: false,
            ability: 0,
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::Related,
        )],
    )],
    ..CardRules::EMPTY
};
