pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    }],
    ..CardRules::EMPTY
};
