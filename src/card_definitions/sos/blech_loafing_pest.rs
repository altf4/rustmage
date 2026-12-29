// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            &[
                BattlefieldFilter {
                    subtype: Some("Pest"),
                    ..BattlefieldFilter::YOURS
                },
                BattlefieldFilter {
                    subtype: Some("Bat"),
                    ..BattlefieldFilter::YOURS
                },
                BattlefieldFilter {
                    subtype: Some("Insect"),
                    ..BattlefieldFilter::YOURS
                },
                BattlefieldFilter {
                    subtype: Some("Snake"),
                    ..BattlefieldFilter::YOURS
                },
                BattlefieldFilter {
                    subtype: Some("Spider"),
                    ..BattlefieldFilter::YOURS
                },
            ],
            BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            },
        )],
    }],
    ..CardRules::EMPTY
};
