pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureDamaged {
            relation: CastRelation::Any,
        },
        &[
            Instruction::may_for(PlayerSet::EventObjectController, 1),
            Instruction::ExileTopLibrary {
                players: PlayerSet::EventObjectController,
                amount: AmountValue::DamageReceivedAmount,
                result: LibraryExile::Grant(ExileGrant {
                    recipient: ExileRecipient::Owner,
                    ..ExileGrant::play(ExileWindow::ThroughNextTurn)
                }),
            },
        ],
    )],
    ..CardRules::EMPTY
};
