pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::RevealTargetHandSubsetDiscard(
            AmountValue::Stat(StatValue::PartySize),
        )],
    }],
    ..CardRules::EMPTY
};
