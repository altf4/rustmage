pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND | ARTIFACT_KIND)),
        program: &[
            Instruction::may(1),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
        ],
    }],
    ..CardRules::EMPTY
};
