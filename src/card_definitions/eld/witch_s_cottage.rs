pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtypeCount {
        subtype: "Swamp",
        minimum: 3,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[
            Instruction::may(1),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
        ],
    }],
    ..CardRules::EMPTY
};
