pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::tap_for_colors::<18>()],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Kicked,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(2)],
    }],
    ..CardRules::EMPTY
};
