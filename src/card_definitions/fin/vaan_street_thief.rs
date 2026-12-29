// Direct typed behavior from the paired Oracle and pinned XMage sources.
const CONTROLLED: BattlefieldFilter = BattlefieldFilter::YOURS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::ControlledSubtypes(&["Scout", "Pirate", "Rogue"]),
                combat_only: true,
                opponent_only: false,
                one_or_more: true,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopMayCastPaidFrom(PlayerSet::DamagedPlayer),
                Instruction::IfOfferedCastCommitted { skip: 1 },
                Instruction::create_tokens(Card(5302), 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::NotOwnedByYou,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[
                    BattlefieldFilter {
                        subtype: Some("Scout"),
                        ..CONTROLLED
                    },
                    BattlefieldFilter {
                        subtype: Some("Pirate"),
                        ..CONTROLLED
                    },
                    BattlefieldFilter {
                        subtype: Some("Rogue"),
                        ..CONTROLLED
                    },
                ],
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
