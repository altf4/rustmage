pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::GREEN,
            },
            ordinal: None,
        },
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::grow(Subject::Targets, 1, 1),
        ],
    }],
    ..CardRules::EMPTY
};
