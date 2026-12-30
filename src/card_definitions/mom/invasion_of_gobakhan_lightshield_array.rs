pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 3,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LookTargetHandMayExileNonlandWithPlaySurcharge(
            printed_nonzero!(2),
        )],
    }],
    ..CardRules::EMPTY
};
