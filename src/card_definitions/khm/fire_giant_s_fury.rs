pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Giant"),
        }),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::DelayTargetEvent {
                event: DelayedTargetEvent::CombatDamageToPlayer,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopPlay {
            player: PlayerSet::Controller,
            amount: AmountValue::DamageEventAmount,
            next_turn: true,
        }],
    }],
    ..CardRules::EMPTY
};
