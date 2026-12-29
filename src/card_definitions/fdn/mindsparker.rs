// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Colors {
                filter: &CastFilter::InstantSorcery,
                mask: colors::WHITE | colors::BLUE,
            },
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::CastingPlayer, 2)],
    )],
    ..CardRules::EMPTY
};
