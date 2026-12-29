pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::copy_tokens(Subject::Source, 1),
        ],
    )],
    ..CardRules::EMPTY
};
