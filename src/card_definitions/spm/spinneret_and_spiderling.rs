// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledSubtypeAttackAtLeast {
                subtype: "Spider",
                minimum: 2,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SourceDealtDamageAtLeast(4),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileTopPlay {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                next_turn: true,
            }],
        },
    ],
    ..CardRules::EMPTY
};
