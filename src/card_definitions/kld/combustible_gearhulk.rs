pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::may_for(PlayerSet::Targeted, 2),
            Instruction::draw(3),
            Instruction::Skip(1),
            Instruction::MillControllerAndDamageTargetPlayerByManaValue(3),
        ],
    }],
    ..CardRules::EMPTY
};
