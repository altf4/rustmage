// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::FoodsSacrificed,
            &[
                Instruction::may(3),
                Instruction::SearchWithoutShuffle(SearchSpec::to_battlefield(
                    SearchFilter::BasicLand,
                    1,
                    true,
                )),
                Instruction::PutSourceInLibrary {
                    origin: crate::engine::Zone::Battlefield,
                    position: LibraryPosition::Bottom,
                },
                Instruction::ShuffleAfterSearches,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
