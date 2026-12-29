pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::up_to(
            usize::MAX,
            TargetRule::Filtered {
                base: &TargetRule::PLAYER,
                predicate: &TargetPredicate::OtherThanEventPlayer,
            },
        ),
        program: &[Instruction::Draw(
            PlayerSet::Targeted,
            AmountValue::EventPlayerStat(StatValue::AttachedToPlayerWithSubtype("Curse")),
        )],
    }],
    ..CardRules::EMPTY
};
