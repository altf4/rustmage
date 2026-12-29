// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::Hideaway,
                public: false,
                maximum_mana_value: None,
            })],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may(1),
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
                    minimum: 20,
                    skip: 1,
                },
                Instruction::PlayHideaway,
            ],
        },
    ],
    ..CardRules::EMPTY
};
