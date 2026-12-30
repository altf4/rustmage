pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[
            Instruction::exile_checking_type(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
