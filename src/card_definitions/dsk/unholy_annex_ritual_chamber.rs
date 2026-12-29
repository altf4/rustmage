const DEMONS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Demon"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(1),
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: DEMONS,
                        minimum: Some(1),
                        maximum: None,
                    },
                    skip: 3,
                },
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
                Instruction::Skip(1),
                Instruction::lose_life(2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDoorUnlocked(RoomDoor::Right),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5671), 1)],
        },
    ],
    extras: &CardExtras {
        room: Some(&RoomSpec {
            halves: [Card(5665), Card(5666)],
            triggers: &[(0, RoomDoor::Left), (1, RoomDoor::Right)],
            static_groups: &[],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
