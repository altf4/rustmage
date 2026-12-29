pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::NONE,
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 1,
        colored: [0, 0, 0, 0, 1, 0],
    })],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Deathtouch,
                    amount: 1,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::permanent(
                ARTIFACT_KIND | ENCHANTMENT_KIND,
                TargetRelation::DamagedPlayer,
            )),
            program: &[Instruction::EXILE],
        },
    ],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Deathtouch, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
