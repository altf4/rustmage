// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::ReturnToBattlefieldWithCounters(&[(
                CounterKind::PlusOne,
                2,
            )])],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                legendary: true,
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::damage_amount(AmountValue::DeathEventPower)],
        },
    ],
    ..CardRules::EMPTY
};
