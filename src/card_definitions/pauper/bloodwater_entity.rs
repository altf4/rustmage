pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[
                Instruction::may(1),
                Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            ],
        },
    ],
    ..CardRules::EMPTY
};
