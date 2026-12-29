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
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::return_targets(ReturnSpec::OWNER),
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
