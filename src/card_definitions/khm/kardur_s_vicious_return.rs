pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeCreatureCost {
                        except_subtype: None,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(2),
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 3 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(1))],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnTargets(ReturnSpec::OWNER),
                Instruction::PutEntryResultCountersIfKinds {
                    kinds: u16::MAX,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                Instruction::GrantEntryResultKeywordsUntilNextTurn(Keywords::HASTE),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
    ],
    ..CardRules::EMPTY
};
