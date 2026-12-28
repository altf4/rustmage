pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDrawForPlayer {
                player: PlayerSet::Controller,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    }],
    ..CardRules::EMPTY
};
