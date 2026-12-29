pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    subtype: Some("Human"),
                    ..CreatureFilter::OTHER_YOURS
                }],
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
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 1)],
    }],
    ..CardRules::EMPTY
};
