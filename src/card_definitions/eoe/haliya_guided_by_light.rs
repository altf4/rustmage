// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::kinds(
                CREATURE_KIND | ARTIFACT_KIND,
            ))),
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::LifeGainedThisTurn,
                    minimum: 3,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        ),
    ],
    extras: &CardExtras {
        warp_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
