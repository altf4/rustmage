pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 7),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::WHITE | colors::BLACK,
            minimum: 7,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: one(TargetRule::OTHER_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Coin,
                1,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: CREATURE_KIND,
                destinations: &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile],
                counters: DepartureCounters::Kind(CounterKind::Coin),
                ..DepartureRule::ANY
            }),
            &[Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL)],
        ),
    ],
    ..CardRules::EMPTY
};
