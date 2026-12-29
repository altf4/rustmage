// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::in_your_graveyard(1)),
        program: &[
            Instruction::If {
                guard: StepGuard::SourceSneakedThisTurn,
                skip: 2,
            },
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    }],
    extras: &CardExtras {
        sneak_costs: &[ManaCost {
            colored: [1, 0, 1, 0, 0, 0],
            generic: 2,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
