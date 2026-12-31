pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnGraveyardCreaturesAtMostWithDelayedStep {
                maximum: AmountValue::ChosenX,
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                ability: 0,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileDelayedBattlefieldObjects],
    )],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
