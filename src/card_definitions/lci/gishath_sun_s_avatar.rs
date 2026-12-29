pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::TRAMPLE
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    LibrarySelectionFilter::Subtype("Dinosaur"),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Amount(AmountValue::DamageEventAmount),
            destination: LibraryPickDestination::Battlefield,
            public: true,
            maximum_mana_value: None,
        })],
    }],
    ..CardRules::EMPTY
};
