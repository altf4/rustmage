pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::BLUE,
            },
            ordinal: None,
        },
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::mill(PlayerSet::Targeted, 2),
        ],
    }],
    ..CardRules::EMPTY
};
