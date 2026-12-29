pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(6),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::ExcludingKinds(CREATURE_KIND | LAND_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    }],
    ..CardRules::EMPTY
};
