// Oracle and official Star Trek release notes reviewed; XMage class absent at the pinned revision.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryToSacrificeAtNextOwnEndStep(
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilKindsCount {
                    kinds: LAND_KIND,
                    count: 2,
                },
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            },
        )],
    }],
    ..CardRules::EMPTY
};
