pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::FirstMulticolored,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(
            PlayerSet::OtherThanCastingPlayer,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
