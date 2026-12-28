pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1))],
    }],

    ..CardRules::EMPTY
};
