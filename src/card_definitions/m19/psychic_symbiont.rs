pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
