// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileTopPlay {
                player: PlayerSet::Controller,
                amount: AmountValue::Stat(StatValue::CardTypes(CountFilter {
                    exclude: LAND_KIND,
                    other: true,
                    ..CountFilter::controlled(0)
                })),
                next_turn: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
