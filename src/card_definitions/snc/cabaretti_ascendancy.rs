pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(1),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND | PLANESWALKER_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::OptionalBottom,
            },
        ))],
    }],
    ..CardRules::EMPTY
};
