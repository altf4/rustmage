pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[
            Instruction::may(1),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
        ],
    }],
    activated: &[ActivatedAbility::TAP_BLACK],
    ..CardRules::EMPTY
};
