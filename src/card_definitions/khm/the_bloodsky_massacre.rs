pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(9299), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleAttackTriggerThisTurn { ability: 3 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddRetainedManaScaled {
                color: 3,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Berserker"),
                    ..CountFilter::controlled(0)
                })),
                retention: ManaRetention::Turn,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedCreatureAttacksSubtypeAny(&["Berserker"]),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1), Instruction::lose_life(1)],
        },
    ],
    ..CardRules::EMPTY
};
