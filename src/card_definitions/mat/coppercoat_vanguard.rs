pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Human")],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
            StaticAbilityFragment::ControlledPermanentWard {
                filter: ControlledPermanentFilter {
                    subtype: Some("Human"),
                    ..ControlledPermanentFilter::ANY
                },
                other: true,
                ability: 0,
            },
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Related,
        )],
    )],
    ..CardRules::EMPTY
};
