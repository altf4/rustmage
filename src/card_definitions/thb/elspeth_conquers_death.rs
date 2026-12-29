pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::Object(ObjectTarget {
                min_mana: 3,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::IncreaseOpposingNoncreatureSpellCostUntilNextTurn(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::in_your_graveyard(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::ChooseCounterKindForEntryResult(&[
                    CounterKind::PlusOne,
                    CounterKind::Loyalty,
                ]),
            ],
        },
    ],
    ..CardRules::EMPTY
};
