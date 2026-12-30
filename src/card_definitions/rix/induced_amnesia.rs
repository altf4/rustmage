// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::ExileTargetHandFaceDownLinked,
                Instruction::Draw(PlayerSet::Targeted, AmountValue::MovedCount),
            ],
        },
        TriggeredAbility::dies(&[Instruction::ReturnLinkedExileToHand]),
    ],
    ..CardRules::EMPTY
};
