pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::Impostor,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Kind(CounterKind::Impostor),
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            targets: TargetPlan::up_to(
                1,
                TargetRule::OtherThanEventObject {
                    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                    excluded: None,
                },
            ),
            program: &[
                Instruction::ExileEventGraveyardCard,
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
    ],
    ..CardRules::EMPTY
};
