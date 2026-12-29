// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
                &EntryPredicate::kinds(CREATURE_KIND | ARTIFACT_KIND),
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::LifeGainedThisTurn,
                    minimum: 3,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        },
    ],
    extras: &CardExtras {
        warp_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
