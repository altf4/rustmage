pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                    result: LibraryExile::Remember,
                },
                Instruction::IfExiledLibraryCard {
                    land: false,
                    skip: 1,
                },
                Instruction::GrantExiled(ExileGrant::cast(ExileWindow::ThisTurn)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: Some(3),
            },
            &[Instruction::may(1), Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
