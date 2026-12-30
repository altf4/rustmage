pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                    result: LibraryExile::Link,
                },
                Instruction::GrantExiled(ExileGrant::play(ExileWindow::WhileExiled)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::AtStepWithLinkedExile {
                step: TriggerStep::End,
                relation: CastRelation::You,
            },
            &[
                Instruction::ReturnLinkedExileToGraveyardRememberCount,
                Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::MovedCount),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
