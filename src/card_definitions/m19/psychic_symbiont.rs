pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
