pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::CastingPlayer,
                costs: &[ResolutionCost {
                    mana: ManaCost {
                        generic: 2,
                        colored: [0; 6],
                    },
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::MayCopyCastSpellWithKeywords(Keywords::NONE),
        ],
    }],
    ..CardRules::EMPTY
};
