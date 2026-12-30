const NONCREATURE: TriggerCondition = TriggerCondition::SpellCast {
    relation: CastRelation::You,
    filter: CastFilter::Noncreature,
    ordinal: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(NONCREATURE, &[Instruction::grow(Subject::Source, 1, 1)]),
        TriggeredAbility::untargeted(
            NONCREATURE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5486), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
