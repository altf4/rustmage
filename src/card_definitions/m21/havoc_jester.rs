pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            filter: SacrificeFilter::ANY,
            own_turn: false,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(1)],
    }],
    ..CardRules::EMPTY
};
