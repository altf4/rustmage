pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Enters {
            relation: CastRelation::Opponent,
            other: false,
            predicate: EntryPredicate::kinds(LAND_KIND),
        },
        &[
            // A copy keeps the original land's controller but draws for the copy's controller.
            Instruction::ExileTopLibrary {
                players: PlayerSet::EventPlayer,
                amount: AmountValue::Fixed(2),
                result: LibraryExile::Only,
            },
            Instruction::draw(2),
        ],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
