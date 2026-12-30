// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[
            Instruction::Damage {
                amount: AmountValue::Fixed(2),
                mode: DamageMode::Record(DamageRecord::Players),
            },
            Instruction::gain_life(2),
            Instruction::DiscardDamagedPlayers(1),
        ],
    }],
    ..CardRules::EMPTY
};
