// Extort is untargeted. The paid attack rule changes assignment, never power.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
            &[
                Instruction::MayPayManaAlternatives {
                    costs: &[
                        ManaCost::with_symbols(0, &[ChoiceColor::White]),
                        ManaCost::with_symbols(0, &[ChoiceColor::Black]),
                    ],
                    skip: 1,
                },
                Instruction::DrainOpponents(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YouAttack,
            &[
                Instruction::may_pay_life(2, 1),
                Instruction::CombatDamageByGreaterToughnessThisTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
