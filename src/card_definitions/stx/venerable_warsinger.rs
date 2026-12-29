pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            amount: AmountValue::DamageEventAmount,
            maximum: None,
        }),
        program: &[
            Instruction::may(1),
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
    }],
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
