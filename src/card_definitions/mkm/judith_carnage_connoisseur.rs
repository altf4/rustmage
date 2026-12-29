pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "That spell gains deathtouch and lifelink.",
                &[Instruction::GrantCastSpellKeywords(
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )],
            ),
            SpellMode::untargeted(
                "Create a 2/2 red Imp creature token.",
                &[Instruction::create_tokens(Card(5684), 1)],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
