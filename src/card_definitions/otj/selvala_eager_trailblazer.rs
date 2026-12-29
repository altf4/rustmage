pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5612), 1)],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::DistinctCreaturePowers,
    )])],
    ..CardRules::EMPTY
};
