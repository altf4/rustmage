// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::Any,
            relation: CastRelation::Opponent,
            ordinal: Some(1),
        },
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Opponent,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::IfExiledLibraryCard {
                land: false,
                skip: 1,
            },
            Instruction::CastRememberedExileFree,
        ],
    )],
    ..CardRules::EMPTY
};
