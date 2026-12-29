// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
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
        sneak_costs: &[ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Black],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
