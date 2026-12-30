pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(1),
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            2,
        ))],
    )],
    ..CardRules::EMPTY
};
