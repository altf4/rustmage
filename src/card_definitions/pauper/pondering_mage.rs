pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 3,
                    count: LibrarySelectionCount::Fixed(3),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(3),
                destination: LibraryPickDestination::Top,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::May { skip: 1 },
            Instruction::ShuffleYourLibrary,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
