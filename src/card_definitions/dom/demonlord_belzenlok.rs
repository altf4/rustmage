pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::RepeatExileNonlandToHandThenDamageController {
            repeat_at_mana_value: 4,
        }],
    }],
    ..CardRules::EMPTY
};
