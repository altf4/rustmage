pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::CastingPlayer,
                costs: &[ResolutionCost {
                    mana: generic(2),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::MayCopyCastSpellWithKeywords(Keywords::NONE),
        ],
    )],
    ..CardRules::EMPTY
};
