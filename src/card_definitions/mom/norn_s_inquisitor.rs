pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensEnteringWithCounters {
                token: Card::from_catalogue_id(6068),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(2),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentTransforms {
                subtype: Some("Phyrexian"),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
