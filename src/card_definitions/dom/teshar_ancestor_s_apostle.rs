pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
