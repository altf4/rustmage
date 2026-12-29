pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileGraveyardRememberCards(PlayerSet::Opponent),
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
            Instruction::GrantExiled(ExileGrant {
                payment: ExilePayment::AnyType,
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            }),
            Instruction::ExileResolvingSpell,
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedStepIfAnyExiledCards,
        &[Instruction::ReturnDelayedExiledCardsToGraveyards],
    )],
    ..CardRules::EMPTY
};
