pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::may(1),
            Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Zombie"),
                    ..CountFilter::battlefield(CastRelation::Any, 0)
                })),
            ),
        ],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Black; 2],
    ))],
    ..CardRules::EMPTY
};
