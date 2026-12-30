pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
