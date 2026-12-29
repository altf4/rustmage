pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::up_to(
            1,
            TargetRule::OtherThanEventObject {
                base: &TargetRule::graveyard(0, TargetRelation::Any),
                excluded: None,
            },
        ),
        program: &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    }],
    ..CardRules::EMPTY
};
