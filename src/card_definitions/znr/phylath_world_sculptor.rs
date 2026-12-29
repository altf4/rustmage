const CONTROLLED_BASICS: StatValue = StatValue::Count(CountFilter {
    basic: true,
    ..CountFilter::controlled(LAND_KIND)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5682),
                amount: AmountValue::Stat(CONTROLLED_BASICS),
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::LANDFALL,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Plant"),
            }),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                4,
            )],
        },
    ],
    ..CardRules::EMPTY
};
