// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::surveil(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::CreaturesFromGraveyardEnterYou {
                other: true,
            }),
            &[Instruction::CopyEntryBatchCreature],
        ),
    ],
    ..CardRules::EMPTY
};
