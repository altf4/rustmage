// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Enchantment,
            ordinal: None,
        },
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::grow(Subject::Targets, -2, -2),
        ],
    }],
    ..CardRules::EMPTY
};
