pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensEnteringWithCounters {
                token: Card::from_catalogue_id(6068),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(4),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentTransformsOrEntersTransformed,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfOptionalAbilityUnused { skip: 3 },
                Instruction::MayDraw { skip: 2 },
                Instruction::RecordOncePerTurn,
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
