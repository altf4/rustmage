pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::affect_group(
                BattlefieldGroup::OPPOSING_PLANESWALKERS,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                    target_amount: 0,
                    exile_if_dies: None,
                },
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::DelayNextCreatureSpell { ability: 3 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedSpellCastCreature,
            &[Instruction::AddCastEntryCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
