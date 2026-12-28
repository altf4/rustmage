pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfOrOtherControlledSubtypeDies("Zombie"),
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(1),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Subtype("Zombie"),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::OptionalGraveyard,
            },
        ))],
    }],
    ..CardRules::EMPTY
};
