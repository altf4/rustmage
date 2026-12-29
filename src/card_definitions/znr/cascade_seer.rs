pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ArrangeLibrary {
            player: PlayerSet::Controller,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::Stat(StatValue::PartySize),
        }],
    }],
    ..CardRules::EMPTY
};
