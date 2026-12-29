pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Colors(colors::RED | colors::GREEN),
        }),
        program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    }],
    ..CardRules::EMPTY
};
