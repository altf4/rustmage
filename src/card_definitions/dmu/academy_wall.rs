pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        &[
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
