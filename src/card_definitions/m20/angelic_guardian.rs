pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::attack_with(1, AttackerFilter::Any),
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowDeclaredAttackers {
            power: 0,
            toughness: 0,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    }],
    ..CardRules::EMPTY
};
