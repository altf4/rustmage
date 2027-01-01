pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Any,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        &[
            Instruction::grow(Subject::Source, 2, 0),
            Instruction::GrantSelfAbility(crate::engine::SelfGrantedAbilityKind::Intimidate),
        ],
    )],
    ..CardRules::EMPTY
};
