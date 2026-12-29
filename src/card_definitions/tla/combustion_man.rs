// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(object(0)),
        program: &[
            Instruction::may_for(PlayerSet::TargetController, 2),
            Instruction::DamagePlayers(PlayerSet::TargetController, AmountValue::SourcePower),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    }],
    ..CardRules::EMPTY
};
