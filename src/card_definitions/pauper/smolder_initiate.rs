pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::BLACK,
            },
            ordinal: None,
        },
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
