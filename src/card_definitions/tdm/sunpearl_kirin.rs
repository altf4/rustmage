// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_NONLAND_PERMANENT_YOU_CONTROL),
        program: &[Instruction::ReturnToHandDrawForTokens],
    }],
    ..CardRules::EMPTY
};
