pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
                &EntryPredicate::kinds(ENCHANTMENT_KIND),
            )),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::SourceOrControlledEnchantedCreature,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::MayCopyNonlegendaryPermanentOncePerTurn {
                kinds: ENCHANTMENT_KIND,
            }],
        },
    ],
    ..CardRules::EMPTY
};
