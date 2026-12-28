pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 3,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Kinds(16),
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomAny,
        })],
    }],
    ..CardRules::EMPTY
};
