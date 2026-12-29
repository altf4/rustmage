// Complete Saga; each damage recipient is frozen before one simultaneous batch.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5312), 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Villain")],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Opponent),
                    target_amount: 0,
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5302),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Villain"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
