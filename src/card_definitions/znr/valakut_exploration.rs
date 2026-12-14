pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRememberLinked {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantRememberedExilePlayWhileExiled,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStepWithLinkedExile {
                step: TriggerStep::End,
                relation: CastRelation::You,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnLinkedExileToGraveyardRememberCount,
                Instruction::DamagePlayersScaled(PlayerSet::Opponent, AmountValue::MovedCount),
            ],
        },
    ],
    ..CardRules::EMPTY
};
