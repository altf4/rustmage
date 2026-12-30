pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SacrificedByAny {
            filter: SacrificeFilter::ANY,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
