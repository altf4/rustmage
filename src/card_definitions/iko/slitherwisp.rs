pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::HasAnyKeyword(Keywords::FLASH),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(1),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
