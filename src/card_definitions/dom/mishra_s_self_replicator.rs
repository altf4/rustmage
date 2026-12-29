pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
            Instruction::copy_tokens(Subject::Source, 1),
        ],
    )],
    ..CardRules::EMPTY
};
