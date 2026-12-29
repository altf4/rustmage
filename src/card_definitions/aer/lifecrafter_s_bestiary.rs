pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::YOUR_UPKEEP, &[Instruction::scry(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Creature,
                ordinal: None,
            },
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Green],
                    ))],
                    1,
                ),
                Instruction::draw(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
