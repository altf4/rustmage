pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
        program: &[
            Instruction::may(3),
            Instruction::RememberCount(AmountValue::TargetCardManaValue(0)),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    }],
    ..CardRules::EMPTY
};
