const ELF_OR_ELEMENTAL: LibrarySelectionFilter = LibrarySelectionFilter::AnyOf(&[
    LibrarySelectionFilter::Subtype("Elf"),
    LibrarySelectionFilter::Subtype("Elemental"),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Choice {
                mask: 31,
                amount: 1,
            }),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: ELF_OR_ELEMENTAL,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatch(ELF_OR_ELEMENTAL),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
