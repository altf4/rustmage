// Complete Saga; each damage recipient is frozen before one simultaneous batch.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5312), 2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Villain")],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Opponent),
                    target_amount: 0,
                    exile_if_dies: None,
                },
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5302),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Villain"),
                    ..CountFilter::controlled(0)
                })),
                tapped: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
