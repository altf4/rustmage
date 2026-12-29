pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::may(1),
            Instruction::PutTargetsInLibrary(LibraryPosition::Bottom),
        ],
    }],
    ..CardRules::EMPTY
};
