pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        program: &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 2,
            },
            Instruction::may(1),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 20,
                skip: 1,
            },
            Instruction::RETURN_TO_HAND,
        ],
    }],

    ..CardRules::EMPTY
};
