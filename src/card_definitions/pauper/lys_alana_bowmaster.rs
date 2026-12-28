pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Elf"),
            ordinal: None,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        program: &[Instruction::May { skip: 1 }, Instruction::Damage(2)],
    }],
    ..CardRules::EMPTY
};
