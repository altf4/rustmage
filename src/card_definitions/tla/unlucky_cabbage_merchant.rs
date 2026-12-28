// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5246), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::FoodsSacrificed,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 3 },
                Instruction::SearchWithoutShuffle(SearchSpec::to_battlefield(
                    SearchFilter::BasicLand,
                    1,
                    true,
                )),
                Instruction::PutSourceOnLibraryBottom,
                Instruction::ShuffleAfterSearches,
            ],
        },
    ],
    ..CardRules::EMPTY
};
