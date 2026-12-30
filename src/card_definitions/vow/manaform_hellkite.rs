pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::ManaSpent {
                minimum: 0,
                increment: false,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Noncreature,
                    ordinal: None,
                },
            },
            &[Instruction::CreateSquareTokenThenCleanup {
                token: Card::from_catalogue_id(7803),
                size: AmountValue::ManaSpent,
                cleanup: crate::engine::temporary_tokens::TokenCleanup::NextEndStepExile {
                    ability: 1,
                },
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};
