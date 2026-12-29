pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5300), 1)],
        ),
        TriggeredAbility::enters(
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::ExcludingKinds(CREATURE_KIND | LAND_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(4)),
        offspring_copy: Some(Card(5300)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
