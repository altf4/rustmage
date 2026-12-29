pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        targets: one(TargetRule::Union(&[
            TargetRule::PLAYER,
            object(PLANESWALKER_KIND),
        ])),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
