pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
            Instruction::create_tokens(Card(5246), 1),
        ],
    }],
    ..CardRules::EMPTY
};
