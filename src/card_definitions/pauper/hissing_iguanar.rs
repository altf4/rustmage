pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::Any,
            other: true,
            nontoken: false,
            subtype: None,
        },
        targets: one(TargetRule::Union(&[
            TargetRule::PLAYER,
            object(PLANESWALKER_KIND),
        ])),
        program: &[Instruction::May { skip: 1 }, Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
