pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                event: &TriggerCondition::PlayerDamaged {
                    subject: DamageSubject::ControlledNoncombatSources,
                    combat_only: false,
                    opponent_only: true,
                    one_or_more: false,
                },
            },
            targets: one(TargetRule::permanent(
                CREATURE_KIND,
                TargetRelation::DamagedPlayer,
            )),
            program: &[Instruction::Damage(AmountValue::DamageEventAmount)],
        },
    ],
    ..CardRules::EMPTY
};
