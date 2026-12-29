pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Kicked,
                ordinal: None,
            },
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        TriggeredAbility::enters(
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(5),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::HasKicker,
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
