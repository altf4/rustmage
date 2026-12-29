pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(2),
        },
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Create two 1/1 white Human Soldier creature tokens.",
                &[Instruction::create_tokens(Card(5241), 2)],
            ),
            SpellMode::untargeted(
                "Put a +1/+1 counter on each creature you control.",
                &[Instruction::put_group_counters(
                    BattlefieldGroup::YOUR_CREATURES,
                    CounterKind::PlusOne,
                    1,
                )],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
